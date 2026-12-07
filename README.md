# Lumora Launcher

Desktop launcher Windows untuk server **Lumora Roleplay** (FiveM), dibangun menggunakan **Rust + Tauri v2** dan **Vue 3 + TypeScript + Tailwind CSS v4**.

## Fitur Utama

- **Gerbang & Network Monitor**: Cek jaringan 30 putaran (TCP ping/jitter + FiveM UDP `getinfo` packet loss), grafik sparkline live, dan tombol Connect langsung via `explorer.exe fivem://connect/151.243.226.89:30120`.
- **Pre-Flight Check & Tutup Paksa FiveM**: Deteksi status Discord, Steam, FiveM sedang jalan, serta ruang disk kosong di drive FiveM + tombol 1 klik **Tutup Paksa FiveM** (`FiveM.exe` & subproses GTA).
- **Server Online Watcher & Windows Toast**: Pantau status server setiap 10 detik, kirim notifikasi toast native Windows saat server kembali online, dan opsional **Auto-Connect**.
- **Injeksi `CitizenFX.ini`**: Otomatis memastikan `PoolSizesIncrease`, `DefaultBuild`, dan `SavedBuildNumber` di `[Game]` dengan backup `.lumorabak` + deteksi proses `FiveM.exe` via Win32 API.
- **Statistik 5metrics & Komunitas**: Grafik pemain 24 jam interaktif (`5metrics.dev/server/zjovk4d`), peak/avg/rank global, **Jadwal Restart Kota** & **Patch Notes** dari `launcher.json`, serta kartu **Akun & Whitelist Discord OAuth2** (`http://127.0.0.1:42919/callback`) + endpoint profil/karakter server.
- **Perawatan (Cache & Diagnostik)**:
  - **Cache Downloader**: Download dari CDN VibeGames / URL arsip langsung dengan pause/resume (HTTP `Range`), auto-retry, dan cek ruang disk.
  - **Smart Cache Cleaner**: Hitung ukuran & bersihkan selektif `cache`, `server-cache`, `logs`/`crashes`, opsional `nui-storage` & `server-cache-priv` (tidak pernah menyentuh `game-storage`).
  - **Analisa Crash**: Baca `FiveM.app\logs\CitizenFX_log_*.log` & folder `crashes`, tampilkan deteksi penyebab umum, dan tombol 1 klik **Salin Diagnostik Tiket** untuk Discord.
- **Pengaturan FiveM**:
  - Edit Nickname sekaligus pada `fivem.cfg` (`cl_nickname`) dan Local Storage LevelDB FiveM (`nickOverride`) lengkap dengan backup & rollback otomatis + **Keep for Lumora**.
  - **Global Keybinds** (`bind`) + **Multi-Profile Preset** (simpan/muat/hapus preset keybind per role/job seperti Polisi, EMS, Warga).
  - **Lumora Keybinds** (`rbind`) yang difilter khusus resource server dari 5metrics.
  - **Preset Grafis FPS & Mod Manager**: Ubah `Documents\Rockstar Games\GTA V\settings.xml` (`FPS Boost` / `Seimbang` / `Tinggi` / `Restore` dengan backup `.lumorabak`) dan toggle ON/OFF file `.rpf` di `FiveM.app\mods\`.
  - **Native Discord Rich Presence (RPC)**: Terhubung langsung ke Windows Named Pipe (`\\.\pipe\discord-ipc-0..9`) dengan toggle ON/OFF dan sinkronisasi status launcher/in-game.
- **Remote Status Gate & Self-Update SHA-256**: Membaca `launcher.json` (maintenance, disabled, force update, optional update badge `NEW`, changelog GitHub Releases) dan auto-update binary `.exe` dengan verifikasi SHA-256.

## Konfigurasi Sebelum Produksi

Sesuaikan endpoint server & aplikasi kamu:
1. `src-tauri/src/config.rs` — host `gates` (`151.243.226.89:30120`), link `discords`, `cache_url`, `metrics_id` (`zjovk4d`), `discord_client_id`, dan `account_api_url`.
2. `src-tauri/src/status.rs` — konstanta `STATUS_URL` mengarah ke raw GitHub `launcher.json`.
3. `src-tauri/src/notes.rs` — konstanta `RELEASES_API` mengarah ke GitHub Releases repo kamu.
4. `src/App.vue` — `REPO_URL` untuk link versi di titlebar.
5. **Discord Developer Portal (untuk RPC & OAuth2)**:
   - Buat aplikasi di Discord Developer Portal, salin **Application / Client ID**.
   - Untuk OAuth2 Login, tambahkan Redirect URI: `http://127.0.0.1:42919/callback` (implicit grant token flow).
   - Untuk Whitelist & Character Card, arahkan `accountApiUrl` ke endpoint server yang menerima `?discord_id=<id>` dan mengembalikan JSON `{ "whitelisted": true, "whitelistStatus": "Approved", "queuePriority": "VIP", "characters": [{ "name": "...", "job": "...", "grade": "...", "cash": 0, "bank": 0, "playtimeHours": 0 }] }`.

## Menjalankan & Build

```powershell
# Install dependency frontend
pnpm install

# Mode development (hot reload Vue + Rust Tauri)
pnpm tauri dev

# Build production (.exe & NSIS installer)
pnpm tauri build
```

> **Catatan Windows**: Pastikan `cargo` (`%USERPROFILE%\.cargo\bin`) masuk ke `PATH` dan Visual Studio C++ Build Tools sudah terpasang.
