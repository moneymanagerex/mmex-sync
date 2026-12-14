---
layout: default
title: Privacy Agreement - MMEX Sync
nav_order: 6
---

# MMEX Sync (Beta) - Privacy Policy, Disclaimer & Terms of Use

### Terms of Use (Beta)

By using the **MMEX Sync Engine** system, you agree to the following terms and conditions:

1. **Beta Software Nature:** You confirm that you are aware that this software is currently in **Beta**. While designed to be safe and reliable, it should only be used with real financial data if you maintain up-to-date backup copies.
2. **Self-Managed Backend:** `mmex-sync` connects exclusively to the PocketBase instance you configure (either on your local network / self-hosted server or on your own PocketBase Cloud account). The `mmex-sync` developers **do not host, inspect, or have access to** your synchronized financial data.
3. **Third-Party Hosting:** If you choose to host your PocketBase instance on a third-party service such as PocketBase Cloud, your server data is subject to that provider's terms of service and privacy policy.

### 1. Purpose of the Beta
**MMEX Sync** is an open-source **Beta** synchronization engine for Money Manager Ex, under active development and community testing. It is not a commercial product.

### 2. Assumption of Risk & Liability (Disclaimer)
* **Production Database Risk**: While the system is designed to be safe, using this Beta software with a **production or real financial database** is done at the user's own risk. By using this tool, the user explicitly accepts all risks of potential data loss, corruption, or inconsistency within their local SQLite (`.mmb` / `.emb`) file.
* **No Liability**: The developers shall not be held responsible for any financial discrepancies, loss of information, or damages arising from the use of this Beta synchronization tool.
* **No Guarantees**: The software is provided "AS-IS" without any warranties regarding uptime, data integrity, or synchronization accuracy.

### 3. Data Privacy & Handling
* **No Data Inspection**: The developers **do not read, process, or use your synchronized data** for debugging, validation, or any other purposes. All data remains under your control on your own PocketBase instance.
* **Support & Debugging**: If a user encounters an issue, they are encouraged to report it via **GitHub Issues**. Debugging is handled strictly through anonymized logs or sample databases provided voluntarily by the user.
* **Data Ownership & Persistence**:
    * All financial data remains stored on the **user's local device**.
    * The PocketBase backend serves only as a bridge to synchronize data between your devices.
    * **Remote deletion does not imply local deletion**: Deleting records or your PocketBase instance will not delete the local database on your PC unless those deletions are synced.

### 4. Security
* **Encryption in Transit**: Data transmission between `mmex-sync` / the Android app and a remote PocketBase server should use HTTPS (enabled by default on PocketBase Cloud or via a reverse proxy on self-hosted setups).
* **Local Secret Protection**: Session tokens and optional `.emb` database passwords are encrypted locally with AES-256-GCM; plaintext remote passwords are never saved to disk.

### 5. User Agreement
By using **MMEX Sync (Beta)**, you acknowledge that you have read, understood, and agreed to these terms. You are strongly advised to **back up your local database** before performing any synchronization tasks.
