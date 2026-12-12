#![allow(dead_code)]

use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{error, info, warn};

use crate::config::ConfigManager;
use crate::db::DatabaseService;
use crate::error::SyncError;
use crate::remoteserver::RemoteServer;
use crate::sync::engine::{SyncEngine, SyncOptions, SyncStats};
use crate::util::LauncherCommand;

/// Configurazione per il SyncRunner
#[derive(Debug, Clone)]
pub struct RunnerConfig<'a> {
    pub profile_name: String,
    pub db_path: &'a Path,
    pub mmex_exe: Option<&'a str>,
    pub default_mode: String,
    pub options: SyncOptions,
    pub last_sync: Option<String>,
    pub nowait: bool,
    pub pre_auth_error: Option<String>,
}

/// Runner per le diverse modalità operative (Sync, Run, Watch)
pub struct SyncRunner<'a> {
    db: &'a mut DatabaseService,
    remote: &'a mut dyn RemoteServer,
    config_mgr: &'a ConfigManager,
    profile_name: String,
    db_path: &'a Path,
    mmex_exe: Option<&'a str>,
    default_mode: String,
    options: SyncOptions,
    last_sync: Option<String>,
    nowait: bool,
    pre_auth_error: Option<String>,
}

impl<'a> SyncRunner<'a> {
    pub fn new(
        db: &'a mut DatabaseService,
        remote: &'a mut dyn RemoteServer,
        config_mgr: &'a ConfigManager,
        config: RunnerConfig<'a>,
    ) -> Self {
        Self {
            db,
            remote,
            config_mgr,
            profile_name: config.profile_name,
            db_path: config.db_path,
            mmex_exe: config.mmex_exe,
            default_mode: config.default_mode,
            options: config.options,
            last_sync: config.last_sync,
            nowait: config.nowait,
            pre_auth_error: config.pre_auth_error,
        }
    }

    /// Esegue la modalità operativa richiesta
    pub async fn run(mut self, requested_mode: Option<&str>) -> Result<(), SyncError> {
        let mode = requested_mode
            .unwrap_or(self.default_mode.as_str())
            .to_lowercase();
        info!(
            "{}",
            crate::i18n::t_fmt("sync.runner_start_mode", &[("mode", &mode.to_uppercase())])
        );

        match mode.as_str() {
            "run" => self.execute_run_mode().await,
            "watch" => self.execute_watch_mode().await,
            _ => self.execute_sync_mode().await.map(|_| ()),
        }
    }

    /// Chiede all'utente da terminale se desidera avviare comunque MMEX nonostante un errore di sync
    fn confirm_launch_mmex_on_error(&self, error_msg: &str) -> bool {
        if self.nowait {
            return false;
        }
        print!(
            "{}",
            crate::i18n::t_fmt("sync.confirm_launch_mmex_prompt", &[("error", error_msg)])
        );
        let _ = io::stdout().flush();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_ok() {
            let answer = input.trim().to_lowercase();
            matches!(answer.as_str(), "y" | "yes" | "s" | "si")
        } else {
            false
        }
    }

    /// Modalità SYNC: esecuzione del ciclo PUSH + PULL
    async fn execute_sync_mode(&mut self) -> Result<SyncStats, SyncError> {
        if let Some(auth_err) = &self.pre_auth_error {
            return Err(SyncError::RemoteAuth(auth_err.clone()));
        }

        if (self.options.push || self.options.pull) && !self.remote.is_token_valid() {
            return Err(SyncError::RemoteAuth(
                crate::i18n::t("sync.token_invalid_or_expired").to_string(),
            ));
        }

        let mut engine = SyncEngine::new(
            self.db,
            self.remote,
            self.options.clone(),
            self.last_sync.clone(),
        );

        let (stats, new_timestamp) = engine.run_cycle().await?;

        if let Some(ts) = new_timestamp {
            self.last_sync = Some(ts.clone());
            let mut profile = self.config_mgr.load_profile(&self.profile_name)?;
            profile.last_sync = Some(ts);
            self.config_mgr.save_profile(&self.profile_name, &profile)?;
            info!("{}", crate::i18n::t("sync.timestamp_saved"));
        }

        Ok(stats)
    }

    /// Modalità RUN: Sync iniziale -> Avvia MMEX e attende chiusura -> Sync finale
    async fn execute_run_mode(&mut self) -> Result<(), SyncError> {
        let launcher = match self.mmex_exe.and_then(LauncherCommand::parse) {
            Some(cmd) if cmd.is_available() => cmd,
            _ => {
                warn!("{}", crate::i18n::t("sync.mmex_not_configured_fallback"));
                return self.execute_sync_mode().await.map(|_| ());
            }
        };

        info!("{}", crate::i18n::t("sync.pre_sync_start"));
        match self.execute_sync_mode().await {
            Ok(stats) if stats.errors == 0 => {}
            Ok(stats) => {
                let summary = crate::i18n::t_fmt(
                    "sync.partial_sync_warning",
                    &[
                        ("errors", &stats.errors.to_string()),
                        ("pushed", &stats.pushed_records.to_string()),
                        ("pulled", &stats.pulled_records.to_string()),
                        ("deleted", &stats.deleted_records.to_string()),
                        ("conflicts", &stats.conflicts_resolved.to_string()),
                    ],
                );
                if self.confirm_launch_mmex_on_error(&summary) {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_anyway_confirmed"));
                } else {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_cancelled"));
                    return Err(SyncError::General(summary));
                }
            }
            Err(err) => {
                error!("{}", err);
                if self.confirm_launch_mmex_on_error(&err.to_string()) {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_anyway_confirmed"));
                } else {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_cancelled"));
                    return Err(err);
                }
            }
        }

        info!(
            "{}",
            crate::i18n::t_fmt(
                "sync.mmex_process_start",
                &[
                    ("exe", &launcher.display_command()),
                    ("db", &self.db_path.display().to_string())
                ]
            )
        );
        let status = launcher
            .build_command(self.db_path)
            .status()
            .map_err(SyncError::Io)?;

        info!(
            "{}",
            crate::i18n::t_fmt(
                "sync.mmex_process_finished",
                &[("status", &status.to_string())]
            )
        );
        self.db.reload_if_emb()?;
        self.execute_sync_mode().await?;

        Ok(())
    }

    /// Modalità WATCH: Sync iniziale -> Avvio MMEX (detached) -> Monitoraggio variazioni
    async fn execute_watch_mode(&mut self) -> Result<(), SyncError> {
        info!("{}", crate::i18n::t("sync.watch_pre_sync_start"));
        match self.execute_sync_mode().await {
            Ok(stats) if stats.errors == 0 => {}
            Ok(stats) => {
                let summary = crate::i18n::t_fmt(
                    "sync.partial_sync_warning",
                    &[
                        ("errors", &stats.errors.to_string()),
                        ("pushed", &stats.pushed_records.to_string()),
                        ("pulled", &stats.pulled_records.to_string()),
                        ("deleted", &stats.deleted_records.to_string()),
                        ("conflicts", &stats.conflicts_resolved.to_string()),
                    ],
                );
                if self.confirm_launch_mmex_on_error(&summary) {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_anyway_confirmed"));
                } else {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_cancelled"));
                    return Err(SyncError::General(summary));
                }
            }
            Err(err) => {
                error!("{}", err);
                if self.confirm_launch_mmex_on_error(&err.to_string()) {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_anyway_confirmed"));
                } else {
                    warn!("{}", crate::i18n::t("sync.launch_mmex_cancelled"));
                    return Err(err);
                }
            }
        }

        if let Some(launcher) = self.mmex_exe.and_then(LauncherCommand::parse) {
            if launcher.is_available() {
                info!("{}", crate::i18n::t("sync.mmex_background_start"));
                let _ = launcher.build_command(self.db_path).spawn();
            }
        }

        info!("{}", crate::i18n::t("sync.watch_active"));

        let mut last_modified = std::fs::metadata(self.db_path)
            .and_then(|m| m.modified())
            .ok();
        let check_interval = Duration::from_secs(3);

        loop {
            sleep(check_interval).await;

            let current_mod = std::fs::metadata(self.db_path)
                .and_then(|m| m.modified())
                .ok();
            if current_mod != last_modified && current_mod.is_some() {
                info!("{}", crate::i18n::t("sync.watch_file_changed"));
                last_modified = current_mod;

                if self.db.reload_if_emb().is_ok() {
                    let mut engine = SyncEngine::new(
                        self.db,
                        self.remote,
                        self.options.clone(),
                        self.last_sync.clone(),
                    );

                    if let Ok((_stats, Some(ts))) = engine.run_cycle().await {
                        self.last_sync = Some(ts.clone());
                        if let Ok(mut profile) = self.config_mgr.load_profile(&self.profile_name) {
                            profile.last_sync = Some(ts);
                            let _ = self.config_mgr.save_profile(&self.profile_name, &profile);
                        }
                        last_modified = std::fs::metadata(self.db_path)
                            .and_then(|m| m.modified())
                            .ok();
                    }
                }
            }
        }
    }
}
