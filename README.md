<p align="center">
  <img src="./src-tauri/icons/app-icon.svg" width="128" alt="PSPackForge Jailbreak Host logo" />
</p>
<h1 align="center">PSPackForge Jailbreak Host</h1>
<p align="center">
  <a href="https://pspackforge.com/jailbreak-host"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fpspackforge.com%2Fupdates%2Fjb-host%2Flatest.json&query=%24.version&prefix=v&label=version&color=06B6D4&style=flat-square" alt="Latest live version" /></a>
  <a href="https://github.com/PSPackForge/pspackforge-jailbreak-host/releases"><img src="https://img.shields.io/github/v/release/PSPackForge/pspackforge-jailbreak-host?label=release&color=4F46E5&style=flat-square" alt="Latest GitHub release" /></a>
  <a href="https://pspackforge.com/jailbreak-host#elnino-offline"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fpspackforge.com%2Fdownloads%2Flatest%2Fpspackforge-elnino-installer.json&query=%24.version&label=ElNino%20Installer&color=0E7490&style=flat-square" alt="ElNino Installer ELF version" /></a>
  <a href="https://pspackforge.com/jailbreak-host#jb-host-downloads"><img src="https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20CLI-0F172A?style=flat-square" alt="Supported platforms" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-059669?style=flat-square" alt="PolyForm Noncommercial 1.0.0 License" /></a>
</p>
<p align="center">
  Standalone, clean-room Rust DNS + HTTP/HTTPS User's Guide host with a cross-platform <b>Tauri v2 + React/Tailwind</b> desktop app and headless CLI — extracted from <a href="https://pspackforge.com/"><b>PSPackForge</b></a>.<br>
  Supports <b>macOS (Apple Silicon &amp; Intel)</b>, <b>Windows</b>, <b>Linux</b>, and <b>headless servers / Raspberry Pi</b>.
</p>

<p align="center">
  <a href="https://pspackforge.com/jailbreak-host">Website &amp; Downloads</a> |
  <a href="#core-capabilities">Capabilities</a> |
  <a href="#setup-instructions">Quick Start</a> |
  <a href="docs/release-notes.md">Release Notes</a> |
  <a href="#for-developers">CLI &amp; Build</a> |
  <a href="#credits">Credits</a>
</p>

---

## Why PSPackForge Jailbreak Host?

Bootstrapping a jailbroken PS5 or PS4 shouldn't require third-party web hosts, fragile Python scripts, or exposing your console to Sony firmware update servers. PSPackForge Jailbreak Host packages the entire local host stack into one lightweight native companion:

- **Strict Offline-Isolated DNS (`UDP :53`).** Resolves only your selected User's Guide / exploit host domains to your LAN IP and returns `NXDOMAIN` for Sony firmware updates, PSN, telemetry, CDN, and external traffic.
- **One Host for PS5 (`3.00–14.42`) & PS4 (`4.50–14.04`).** Runtime-syncs **PS5 WebKit Autoloader**, **ElNino**, and **WebKitty** directly from their official upstream repositories — zero third-party exploit code is bundled or redistributed.
- **Offline Media-Tab Launcher (`PSPF00014` · Beta).** Includes a clean-room **ElNino Offline Cacher** and segregated PS5 installer payload (`PSPackForge-ElNino-Installer.elf`) for offline PS5 `14.00–14.42` execution with zero internet dependency after caching.
- **Desktop App + Headless CLI.** Use the native Tauri v2 desktop app (with signed automatic updates and System/Light/Dark appearance syncing) or run the pure-Rust `pspackforge-jb-host` binary headlessly on a home server or Raspberry Pi.

## Core Capabilities

- **Cross-Platform Desktop App & Headless CLI** — Flagship PSPackForge UI with dynamic **System / Light / Dark** appearance (including live macOS time-of-day switching & native title bar sync), Always-on-Top pin mode, in-app **What's New** changelog, and signed automatic updates from `https://pspackforge.com/updates/jb-host/latest.json`, plus a pure-Rust headless CLI (`pspackforge-jb-host`).
- **Strict Offline-Isolated DNS Server (`UDP :53`)** — Resolves only allowed User's Guide / exploit host domains (`manuals.playstation.net`, `webkitty.arabpixel.net`, `breadjs.github.io`) to your LAN IP and blocks all Sony update, PSN, telemetry, CDN, and external domains with `NXDOMAIN`.
- **HTTP (`:80`) & Self-Signed HTTPS (`:443`) Host** — Generates an in-memory self-signed TLS certificate via `rcgen` + `tokio-rustls` (`ring` crypto provider), handles `/document/...` User's Guide redirects, and supports macOS `pfctl` port forwarding when binding privileged ports (`< 1024`).
- **Runtime-Fetched Upstream Exploit Hosts** — Downloads exploit bundles directly from upstream GitHub repositories on user request (zero third-party exploit code or binaries are bundled in this repository):
  - **WebKit Autoloader** (`PS5 3.00–13.60`) — [`itsPLK/ps5-webkit-autoloader`](https://github.com/itsPLK/ps5-webkit-autoloader) (`GPL-3.0`)
  - **ElNino** (`PS5 14.00–14.42+`, auto-detected on sync) — [`BreadJS/elnino`](https://github.com/BreadJS/elnino) (`GPL-3.0`, by BreadJS, Ascend & GK1899)
  - **WebKitty** (`PS4 4.50–14.04`) — [`ArabPixel/WebKitty`](https://github.com/ArabPixel/WebKitty) (with one-click **PS4 Essential Pack**: Disable Updates + PS4-Websrv + PS4 Helper `:7773`)
- **ElNino Offline Cacher & PS5 Media-Tab App Installer (`PSPF00014` · Beta)** — Clean-room offline HTML5 AppCache engine + segregated PS5 installer payload (`ps5-elnino-installer/PSPackForge-ElNino-Installer.elf`) that fetches your runtime-synced [`BreadJS/elnino`](https://github.com/BreadJS/elnino) files over LAN, neutralizes `?v=Date.now()` cache-busters on the fly, gates caching to PS5 `14.00–14.42`, verifies a trailing `complete.json` integrity sentinel, serves a stable Media-tab pointer launcher (`/app/index.html` → `/elnino/index.html` + direct offline Payload Manager button), offers user-confirmed WebKit AppCache repair (`POST /repair`) + diagnostic logging (`/data/pspackforge_elnino/install.log`), and stages `payloads/*.elf` locally for offline `file:/` launch via `elfldr`.
- **One-Click PS5 & PS4 Helper + Payload Delivery** — Runtime-fetched delivery of official **PSPackForge PS5 Helper** (`:7773`) and **PSPackForge PS4 Helper** (`:7773` + yield-safe Remote Package Installer `:12800`) directly from `https://pspackforge.com/downloads/latest/`, plus optional `drakmor/nanoDNS` (with `bind6=::` IPv6 leak protection), `seregonwar/zftpd`, or any user-supplied `.elf`/`.bin` payload over `elfldr (:9021)`, `BinLoader (:9090)`, or `Payload Manager (:8084)`.

## Setup Instructions

1. Download the signed installer for **macOS**, **Windows**, or **Linux** from [pspackforge.com/jailbreak-host](https://pspackforge.com/jailbreak-host#jb-host-downloads) (or build the headless CLI below).
2. Choose your mode (**PS5 WebKit Autoloader**, **PS5 ElNino**, or **PS4 WebKitty**), click **Sync Upstream**, and start the host.
3. On your PS5 or PS4, open **Settings → Network → Set Up Internet Connection → Advanced Settings** and set **Primary DNS** to your computer's LAN IP shown in the app (and **Secondary DNS** to `0.0.0.0`).
4. Open **Settings → User's Guide** on the console to load your local host immediately.
5. *(Optional, PS5 `14.00–14.42` · Beta)* Click **Install Media-Tab App (`PSPF00014`)** to install the offline launcher tile, then open **ElNino Offline** once while connected to your host to cache ElNino locally.

## Documentation & Companion Properties

| Resource | Coverage |
| :--- | :--- |
| [docs/release-notes.md](docs/release-notes.md) | Latest user-facing release notes and version history |
| [pspackforge.com/jailbreak-host](https://pspackforge.com/jailbreak-host) | Official companion page, signed downloads, and auto-updater feed |
| [pspackforge.com/guides/jailbreak](https://pspackforge.com/guides/jailbreak) | Step-by-step PS5 & PS4 Jailbreak Host setup and DNS guide |
| [PSPackForge (Full Desktop Suite)](https://pspackforge.com/) | Complete catalog, Workshop converter, multi-console storage, and dual-pane File Manager |
| [payloads.pspackforge.com](https://payloads.pspackforge.com/) | Official PS5 Payload Repository for `PSPackForge-Helper.elf` |

## For Developers

<details>
<summary><i>Local development, tests, headless CLI &amp; production builds</i></summary>

Requires **Node.js 20+** and **Rust 1.94+** (headless CLI core requires Rust **1.88+**).

```bash
# Install frontend dependencies
npm install

# Run desktop app in development mode
npm run tauri -- dev

# Type-check & build frontend + run all Rust workspace tests
npm run build
cargo test --workspace --locked

# Run PS5 ElNino Offline Installer C unit tests (macOS / Linux)
make -C ps5-elnino-installer test

# Build production desktop bundle (macOS .dmg / Windows .msi / Linux .AppImage)
npm run tauri -- build

# Headless CLI examples
cargo run --locked --bin pspackforge-jb-host -- --version
cargo run --locked --bin pspackforge-jb-host -- sync autoloader
cargo run --locked --bin pspackforge-jb-host -- serve --mode autoloader --dns-port 1053 --http-port 8080 --https-port 8443
cargo run --locked --bin pspackforge-jb-host -- send-elnino-installer --host 192.168.1.50 --port 9021
```

Cross-platform release builds for **macOS (Apple Silicon `aarch64-apple-darwin` & Intel `x86_64-apple-darwin`)**, **Windows**, and **Linux** plus `PSPackForge-ElNino-Installer.elf` (`ps5-payload-dev/sdk`) are automated via [`.github/workflows/release.yml`](.github/workflows/release.yml) and published with signed auto-updates to `https://pspackforge.com/updates/jb-host/latest.json`.

</details>

## Credits

PSPackForge Jailbreak Host is an independent, clean-room implementation written from scratch that interoperates with public protocols, payload loaders, and runtime-synced upstream projects built by:

- **elfldr & PS5 Payload SDK** by John Törnblom / `ps5-payload-dev` — [github.com/ps5-payload-dev/elfldr](https://github.com/ps5-payload-dev/elfldr) & [github.com/ps5-payload-dev/sdk](https://github.com/ps5-payload-dev/sdk) — PS5 ELF payload loader (`9021`) & open-source PS5 Payload SDK powering `PSPackForge-ElNino-Installer.elf` and `PSPackForge-Helper.elf`
- **PS4 Payload SDK** by John Törnblom / `ps4-payload-dev` — [github.com/ps4-payload-dev/sdk](https://github.com/ps4-payload-dev/sdk) — Open-source PS4 Payload SDK powering `PSPackForge-Helper-PS4.elf`
- **PS5 WebKit Autoloader** by itsPLK — [github.com/itsPLK/ps5-webkit-autoloader](https://github.com/itsPLK/ps5-webkit-autoloader) — Runtime-synced PS5 `3.00–13.60` WebKit autoloader
- **PS5 Payload Manager** by itsPLK — [github.com/itsPLK/ps5-payload-manager](https://github.com/itsPLK/ps5-payload-manager) — Payload dashboard & HTTP API (`8084`)
- **ElNino** by BreadJS, Ascend & GK1899 — [github.com/BreadJS/elnino](https://github.com/BreadJS/elnino) — Runtime-synced PS5 `14.00–14.42` WebKit exploit chain
- **WebKitty** by ArabPixel — [github.com/ArabPixel/WebKitty](https://github.com/ArabPixel/WebKitty) — Runtime-synced PS4 `4.50–14.04` WebKit exploit host
- **nanoDNS** by Drakmor — [github.com/drakmor/nanoDNS](https://github.com/drakmor/nanoDNS) — On-console Sony update DNS blocker
- **zftpd** by seregonwar — [github.com/seregonwar/zftpd](https://github.com/seregonwar/zftpd) — PS5 FTP server payload (`2120`)

## Disclaimer

PSPackForge Jailbreak Host does **not** host, bundle, vendor, or redistribute third-party exploit code, payloads, or copyrighted game files. Upstream exploit bundles and official PSPackForge Helper ELFs are fetched at runtime on user request. Use solely on hardware you own or control, at your own risk.

## License, Attribution & Trademarks

© 2026 [PSPackForge](https://pspackforge.com/) · [Enyutech LLC](https://enyutech.com/). All rights reserved. Created by [David Rodriguez](https://github.com/davidsaulrodriguez).

This repository is **Source-Available** (not OSI-approved open source) under the **[PolyForm Noncommercial License 1.0.0](LICENSE)** (`SPDX: PolyForm-Noncommercial-1.0.0`). You may use, modify, and share this software for permitted **noncommercial** purposes while retaining [`LICENSE`](LICENSE), [`NOTICE`](NOTICE), and clear attribution to **PSPackForge** (`https://pspackforge.com`) and **Enyutech LLC** (`https://enyutech.com`). Commercial use, paid resale, paid hosting, or commercial bundling requires a separate commercial license from Enyutech LLC.

**Trademarks:** "PSPackForge", `pspackforge.com`, `payloads.pspackforge.com`, "Enyutech", "Enyutech LLC", and PSPackForge logos/artwork (including `src-tauri/icons/`) are trademarks of Enyutech LLC. No trademark license is granted by the PolyForm Noncommercial License 1.0.0; third-party forks must replace the PSPackForge icons and wordmarks.

**Separate PS5 Payload Subproject (`ps5-elnino-installer/`):** The standalone `ps5-elnino-installer/` C payload is licensed under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** (see [`ps5-elnino-installer/LICENSE`](ps5-elnino-installer/LICENSE)) because compiled `.elf` binaries link against the `ps5-payload-dev/sdk` CRT (`GPL-3.0`). It is never linked into or embedded inside the PolyForm Noncommercial Rust/Tauri app or CLI — the desktop app and CLI only fetch/locate the compiled `.elf` at runtime and transmit it over TCP to the console.

See [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) for the complete inventory of third-party Rust & npm dependencies.
