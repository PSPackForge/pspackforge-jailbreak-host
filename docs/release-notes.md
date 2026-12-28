# Release Notes — PSPackForge Jailbreak Host

All notable user-facing changes to **PSPackForge Jailbreak Host** are documented here.

## [0.2.0] — 2026-12-27

### Added
- **Zero-USB PS5 Provisioning (`WebKit Autoloader` & `ElNino`):** One-click post-jailbreak provisioning via Payload Manager (`:8084`) directly from the **PSPackForge Payloads Mirror** (`payloads.pspackforge.com`) with **Recommended** (`nexHEN` all-in-one HEN + automatic cleanup of superseded standalone `kstuff-ng`/`elfldr`/`klogsrv` ELFs, 3-second `!3000` boot delay, `PSPackForge-Helper`, `zftpd :2120`, `nanoDNS` with IPv6 `bind6=::` leak guard, `ps5-ddd-bypass`, `NP Fake Signin`, `ShadowMountPlus`, and `ps5-discord-ng` last), **Minimal / Core** (standalone `elfldr`, `zftpd`, `kstuff-ng` / `kstuff-ng-14xx` on ElNino + 3-second delay, `klogsrv`, `PSPackForge-Helper`, `ps5-sync-clock-auto`, `ps5-ddd-bypass`), and **Custom** profiles, plus **Check PS5** and remote **Restart PS5** (`:7773`).
- **Protected Internet Access DNS:** Forwards non-Sony DNS lookups for LAN clients (`1.1.1.1`/`8.8.8.8` with TxID verification) while continuing to block all Sony update, telemetry, and PSN domains (`NXDOMAIN`), allowing Payload Manager mirrors and Homebrew Store to work online while connected to the host.
- **Per-Host Local Sync Cache Cleanup (`Clear (X.X MB)`):** Free disk space by deleting locally synced upstream files for any host mode without leaving stale firmware labels behind.
- **Collapsible & Pop-Out Server Activity Log:** Collapsed by default, auto-expands when starting the host, and opens in a dedicated resizable window (`Pop Out`) alongside one-click **Copy** and **Clear**.

### Improved
- **ElNino Offline Media-Tab App (`PSPF00014`) Out of Beta & Dedicated Port `17773`:** Moved the offline loopback server from `:18183` to dedicated port **`17773`** to eliminate port collisions with `ps5-websrv` and other loopback apps, and graduated the installer out of Beta.
- **Dynamic Firmware Auto-Detection Across All Hosts:** Firmware support badges for **WebKit Autoloader**, **ElNino**, and **WebKitty** are parsed dynamically from synced upstream files with zero hardcoded firmware ranges shown when unsynced or cleared.
- **Active Console IP Priority:** Explicitly entered **Console IP** always takes precedence over auto-detected LAN DNS traffic (`detectedClientIp` is used only as a fallback when Console IP is blank).

### Fixed
- **Payload Manager `v0.6.6` API Compatibility, Mirror Refresh, Legacy Repo Cleanup & Complete `nanodns.ini` Config:** Updated upload (`mode=new`/`replace`), source registration (`/sources_list`, `/sources_set`), automatic legacy **Enyutech Curated Payloads** repo removal, automatic `POST /repository_refresh`, object-conflict `mode=replace&replace_slot=...` handling, `/list_payloads`, delete (`/manage:delete`), Load at Boot config patching (`/set_config`), and full default Sony-blocking `nanodns.ini` generation (`bind6=::` + 8 Sony `[overrides]` + 6 `[exceptions]`) whenever `nanodns.ini` is missing or lacks `[overrides]`.

## [0.1.0] — 2026-12-24

### Added
- **Standalone Multiplatform Desktop App (Tauri v2 + Headless CLI):** Clean-room Rust DNS (`UDP :53`) + HTTP (`:80`) + self-signed HTTPS (`:443`) User's Guide Jailbreak Host for macOS, Windows, and Linux with Sony firmware update & telemetry blocking (`NXDOMAIN`).
- **ElNino Offline Cacher & PS5 Media-Tab App Installer (`PSPF00014` — Beta):** One-click clean-room offline caching & Media-tab app tile installer for **ElNino (PS5 14.00–14.42)** — neutralizes dynamic cache-busters on the fly, enforces a PS5 `14.00–14.42` firmware gate, verifies a trailing `complete.json` cache integrity sentinel, installs a stable **ElNino Offline** Media-tab launcher (`/app/index.html` with **Run ElNino Jailbreak** and **Launch Payload Manager Only** buttons), offers user-confirmed WebKit AppCache repair + browser reopen on cache errors, writes `/data/pspackforge_elnino/install.log` diagnostics, and stages `payloads/*.elf` locally for offline `file:/` launch (with full attribution to **BreadJS/elnino**, runtime-fetched and never bundled), plus a direct `/offline/` host AppCache URL. *(Note: The 14.00–14.42 on-console Media-tab installer is marked Beta pending broader community firmware feedback.)*
- **PS4 Helper (`:7773`) + Built-In Yield-Safe RPI (`:12800`) Delivery:** One-click runtime-fetched delivery of **PSPackForge PS4 Helper** (and PS4 Essential Bundle: Disable Updates + PS4-Websrv + PS4 Helper) via GoldHEN BinLoader (`:9090`), plus **PSPackForge PS5 Helper (`:7773`)** on PS5 modes.
- **Runtime-Fetched Exploit Hosts:** Supports **WebKit Autoloader** (`PS5 3.00–13.60`), **ElNino** (`PS5 14.00–14.42+`, auto-detected from upstream `BreadJS/elnino`), and **WebKitty** (`PS4 4.50–14.04`), plus runtime-fetched `nanoDNS`, `zftpd`, and custom local `.elf`/`.bin` payload sending.
- **Dynamic System / Light / Dark Theme + Native Window Title Bar Sync:** Automatically follows macOS/Windows/Linux system appearance (including dynamic time-of-day switching) with manual Light and Dark overrides that update both the UI and native OS title bar.
- **Built-In Auto-Updates & What's New Changelog:** Signed automatic update checking on launch (`tauri-plugin-updater`), manual Check for Updates with download progress & one-click Install & Relaunch, and an in-app **What's New** release notes viewer.
- **Source-Available Licensing Hygiene:** Published under **PolyForm Noncommercial License 1.0.0** by **Enyutech LLC (PSPackForge)** with full `LICENSE`, `NOTICE`, and `THIRD_PARTY_NOTICES.md` bundled in every build.
