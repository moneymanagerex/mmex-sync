# PocketBase Configuration for MMEX Sync (Beta)

To use **MMEX Sync**, you need a **PocketBase** instance configured with the required collections and permissions. You can either run PocketBase on your **local network** (PC, NAS, Raspberry Pi, Docker) or create a free managed instance on **[PocketBase Cloud](https://pocketbasecloud.com)**.

## 0. Setup

### Option A: PocketBase Cloud (Free Tier)
1. Create a free account and provision a new PocketBase instance on [pocketbasecloud.com](https://pocketbasecloud.com).
2. Open your instance's PocketBase Admin UI (`https://your-instance.pocketbasecloud.com/_/`).
3. Create your superuser/admin credentials.

### Option B: Local Network / Self-Hosted
1. Download PocketBase from the [PocketBase website](https://pocketbase.io/) (choose your OS/architecture).
2. Start the server (use `--http=0.0.0.0:8090` if you want other devices on your LAN, such as Android, to reach it):
   ```bash
   ./pocketbase serve --http=0.0.0.0:8090
   ```
3. Open your PocketBase Admin UI (usually `http://127.0.0.1:8090/_/`).
4. Create your first superuser/admin account.

## 1. Fast Setup (Import Schema)
1. Open your PocketBase Admin UI (`/_/`).
2. Go to **Settings** > **Import collections**.
3. Paste the contents of `pb_schema_selfhost.json` (found in this repository) into the JSON field.
4. Click **Review** and then **Import**.

## 2. API Rules (Security)
Do not use the self-hosted schema with the `users` collection—authenticate using your **superuser/admin** account. The self-hosted schema is designed for single-user private instances and **does not** support multi-user isolation.

## 3. Running Locally
Run PocketBase from the root of the folder where the `pb_data` directory is located:

```bash
./pocketbase serve --http=0.0.0.0:8090
```
