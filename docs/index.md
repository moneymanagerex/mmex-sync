---
layout: default
title: MMEX Sync
description: Sidecar modernization for Money Manager Ex. Multi-device cloud synchronization without modifying the original desktop source code.
nav_order: 1
---

# MMEX Sync (Sidecar Architecture)

<div style="display: flex; gap: 10px; margin-bottom: 20px;">
  <img src="https://img.shields.io/badge/Stage-Beta-yellow?style=for-the-badge" alt="Beta Stage">
  <img src="https://github.com/moneymanagerex/mmex-sync/actions/workflows/release.yml/badge.svg?branch=stable" alt="Production Release">
</div>

<div style="display: flex; gap: 10px; margin-bottom: 20px;">
  <a href="https://github.com/moneymanagerex/mmex-sync/releases/latest"><img src="https://img.shields.io/github/v/release/moneymanagerex/mmex-sync?include_prereleases&label=github%20release" alt="GitHub Release"></a>
</div>

Welcome to the non-intrusive, **"Offline-First"** synchronization system for Money Manager Ex (MMEX). It enables seamless multi-device sync (Windows ↔ Cloud ↔ Android) without requiring any modifications to the core MMEX desktop C++ source code.

![banner](images/mmex-sync-banner.png)

---

## 📺 Demo Video (Windows & Android)

See the synchronization engine in action below:

<div style="display: flex; justify-content: center; align-items: center; margin: 20px 0;">
    <iframe 
        src="https://drive.google.com/file/d/1pKFcdcNuf47BQDFQAtPBOCC_B_BfgwxF/preview" 
        width="640" 
        height="480" 
        allow="autoplay">
    </iframe>
</div>

---

## ⚠️ IMPORTANT: Disclaimer & Warnings

> [!WARNING]
> **This software is currently in BETA.** While actively tested and functional, it is still under development. Always keep a **backup** of your financial database before enabling or running synchronization.

* **No Warranty:** This code is provided "as is" without any warranty of any kind.
* **Liability:** The authors decline any responsibility for data loss, database corruption, or financial discrepancies resulting from the use of this software.
* **Safety First:** Always maintain a fresh **backup** of your database (e.g., `sample_db.mmb`) before syncing.

---

## Application Help
See [Help](HELP.md)

## 💡 Project Pillars

| Concept | Description |
| :--- | :--- |
| **Sidecar Approach** | The engine operates as an external process. It monitors your local SQLite database and syncs data with the PocketBase backend transparently. |
| **Zero Impact** | Utilizes **SQLite Triggers** (via `pb_is_dirty` flags) without needing to recompile or alter the MMEX desktop application. |
| **3-State Protocol** | Protection against infinite synchronization loops through a three-state logic: *Synced*, *Local Change*, or *Cloud Ingress*. |

---

## 🌐 Server Hosting Options

The Sync Engine requires a **PocketBase** backend to coordinate data across devices. You have two main options for setting up your own private server:

1. **PocketBase Cloud — Free Tier (Easiest):** Provision a free managed PocketBase instance at [pocketbasecloud.com](https://pocketbasecloud.com) and import the required collections schema from `pb_schema_selfhost.json`.
2. **Local Network / Self-Hosted Server (Maximum Privacy & Control):** Deploy your own PocketBase instance on your local network (PC, NAS, Raspberry Pi, Docker) or a private VPS using the schema in `pb_schema_selfhost.json`.

---

## 🕹️ Quick Start Guide

For a detailed step-by-step setup procedure (including Android synchronization), please refer to the [Sync Setup Guide](startup.md). To keep your installation up to date, read the [Auto-Update Guide](update.md).

### First Setup
On the first launch, the program will interactively guide you to configure your credentials and database path:

```bash
mmex-sync
```

### Daily Workflow Modes

The following commands automatically manage the lifecycle of the Money Manager Ex application for you:

* **`mmex-sync --run` (The "Sandwich" Sync):** Performs an initial Sync (Pull/Push) ➡️ Launches MMEX and waits for closure ➡️ Performs a final Sync after you close it.
* **`mmex-sync --watch` (Real-Time Sync):** Performs an initial Sync ➡️ Launches MMEX in the background ➡️ Continuously monitors and instantly syncs any local or remote changes.

To set a default mode so you can run the tool by simply typing `mmex-sync`:

```bash
mmex-sync --setDefaultMode=run  # Or watch
```

### 🆙 Auto-Update Commands

* **Check for Updates:** `mmex-sync --checkForUpdate`
* **Download & Install Update:** `mmex-sync --downloadUpdate`

*For more details on the update mechanism, see the [Auto-Update Guide](update.md).*

### Manual Synchronization (Without interface)

* **Full Cycle:** `mmex-sync --sync`
* **Download Only (Pull):** `mmex-sync --sync=pull`
* **Upload Only (Push):** `mmex-sync --sync=push`
* **Force Sync:** `mmex-sync --sync --force` (Processes all records regardless of timestamps).

---

## 🧹 Maintenance Commands

* `mmex-sync --clearDb`: Removes all technical columns and triggers from the local DB, restoring it to a standard MMEX database.
* `mmex-sync --clearServer`: Wipes all data from the PocketBase collections (while keeping your admin user accounts intact).

---

## 📋 Beta Feedback & Issue Reporting

* **Found a bug or have a suggestion?** Open an issue on [GitHub Issues](https://github.com/moneymanagerex/mmex-sync/issues) to help us stabilize the Beta release and improve the synchronization engine.

Before getting started, please make sure you have read our [Privacy Policy & Disclaimer](privacy_agreement.md).
