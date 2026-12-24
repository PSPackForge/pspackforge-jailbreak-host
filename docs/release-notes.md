# Release Notes — PSPackForge Jailbreak Host

All notable user-facing changes to **PSPackForge Jailbreak Host** are documented here.

## [0.1.0] — 2026-12-24

### Added
- **Standalone Multiplatform Desktop App (Tauri v2 + Headless CLI):** Clean-room Rust DNS (`UDP :53`) + HTTP (`:80`) + self-signed HTTPS (`:443`) User's Guide Jailbreak Host for macOS, Windows, and Linux with Sony firmware update & telemetry blocking (`NXDOMAIN`).
- **ElNino Offline Cacher & PS5 Media-Tab App Installer (`PSPF00014` — Beta):** One-click clean-room offline caching & Media-tab app tile installer for **ElNino (PS5 14.00–14.42)** — neutralizes dynamic cache-busters on the fly, enforces a PS5 `14.00–14.42` firmware gate, verifies a trailing `complete.json` cache integrity sentinel, installs a stable **ElNino Offline** Media-tab launcher (`/app/index.html` with **Run ElNino Jailbreak** and **Launch Payload Manager Only** buttons), offers user-confirmed WebKit AppCache repair + browser reopen on cache errors, writes `/data/pspackforge_elnino/install.log` diagnostics, and stages `payloads/*.elf` locally for offline `file:/` launch (with full attribution to **BreadJS/elnino**, runtime-fetched and never bundled), plus a direct `/offline/` host AppCache URL. *(Note: The 14.00–14.42 on-console Media-tab installer is marked Beta pending broader community firmware feedback.)*
- **PS4 Helper (`:7773`) + Built-In Yield-Safe RPI (`:12800`) Delivery:** One-click runtime-fetched delivery of **PSPackForge PS4 Helper** (and PS4 Essential Bundle: Disable Updates + PS4-Websrv + PS4 Helper) via GoldHEN BinLoader (`:9090`), plus **PSPackForge PS5 Helper (`:7773`)** on PS5 modes.
- **Runtime-Fetched Exploit Hosts:** Supports **WebKit Autoloader** (`PS5 3.00–13.60`), **ElNino** (`PS5 14.00–14.42+`, auto-detected from upstream `BreadJS/elnino`), and **WebKitty** (`PS4 4.50–14.04`), plus runtime-fetched `nanoDNS`, `zftpd`, and custom local `.elf`/`.bin` payload sending.
- **Dynamic System / Light / Dark Theme + Native Window Title Bar Sync:** Automatically follows macOS/Windows/Linux system appearance (including dynamic time-of-day switching) with manual Light and Dark overrides that update both the UI and native OS title bar.
- **Built-In Auto-Updates & What's New Changelog:** Signed automatic update checking on launch (`tauri-plugin-updater`), manual Check for Updates with download progress & one-click Install & Relaunch, and an in-app **What's New** release notes viewer.
- **Source-Available Licensing Hygiene:** Published under **PolyForm Noncommercial License 1.0.0** by **Enyutech LLC (PSPackForge)** with full `LICENSE`, `NOTICE`, and `THIRD_PARTY_NOTICES.md` bundled in every build.
