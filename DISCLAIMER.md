# MMEX Sync (Beta) - Privacy Policy & Disclaimer

### 1. Beta Software Status
**MMEX Sync** is currently in **BETA**—under active development and testing of the record-level synchronization engine for Money Manager Ex. It is an open-source community project, not a commercial product.

### 2. Assumption of Risk & Liability (Disclaimer)
* **Database Backup & Risk**: While the system is designed to be safe, using this Beta software with a **production or real financial database** is done at the user's own risk. By using this tool, the user explicitly accepts all risks of potential data loss, corruption, or inconsistency within their local SQLite (`.mmb` / `.emb`) file.
* **No Liability**: The developers shall not be held responsible for any financial discrepancies, loss of information, or damages arising from the use of this Beta synchronization tool.
* **No Guarantees**: The software is provided "AS-IS" without any warranties regarding uptime, data integrity, or synchronization accuracy.

### 3. Data Privacy & Handling
* **Self-Managed Backend**: `mmex-sync` connects exclusively to the PocketBase backend configured by the user (either a local network / self-hosted PocketBase instance or the user's own PocketBase Cloud instance). The `mmex-sync` developers **do not host, read, process, or have access to** your synchronized financial data.
* **Support & Debugging**: If a user encounters an issue, they are encouraged to report it via **GitHub Issues**. Debugging is handled strictly through anonymized logs or sample databases voluntarily provided by the user.
* **Data Ownership & Persistence**:
    * All financial data remains stored on the **user's local device**.
    * The PocketBase backend serves only as a bridge to synchronize data between your devices.
    * **Remote deletion does not imply local deletion**: Deleting records from your PocketBase instance will not delete the local database on your PC unless you sync those deletions.

### 4. Security
* **Encryption in Transit**: Data transmission between `mmex-sync` / the Android app and a remote PocketBase server should use HTTPS (supported out of the box by PocketBase Cloud or via a reverse proxy on self-hosted setups).
* **Local Secret Protection**: Session tokens and optional `.emb` database passwords are stored locally encrypted with AES-256-GCM; plaintext remote passwords are never saved to disk.

### 5. User Agreement
By using **MMEX Sync (Beta)**, you acknowledge that you have read, understood, and agreed to these terms. You are strongly advised to **back up your local database** before performing any synchronization tasks.
