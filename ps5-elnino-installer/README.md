# PSPackForge ElNino Offline Installer (`PSPackForge-ElNino-Installer.elf`)

A clean-room PS5 native payload that caches the user's runtime-synced copy of
**[ElNino](https://github.com/BreadJS/elnino)** offline into PS5 WebKit AppCache
and installs an **ElNino Offline** (`PSPF00014`) app tile into the PS5 **Media**
section — enabling one-click offline jailbreaking after reboot with no PC, DNS,
or internet connection required.

## Upstream Attribution & Clean-Room Design

- **Exploit Chain:** Powered by **[ElNino](https://github.com/BreadJS/elnino)**
  by **BreadJS**, **Ascend**, and **GK1899** (licensed under **GPL-3.0**).
- **Zero Bundled Exploit Code:** This payload contains **no** ElNino exploit
  source code or assets. When pushed from **PSPackForge Jailbreak Host**, it
  downloads the user's own runtime-synced ElNino files over LAN HTTP
  (`/pspf-offline/*`), stages them into `/data/pspackforge_elnino/`, serves
  them temporarily on loopback `127.0.0.1:18183` so PS5 WebKit caches them into
  HTML5 AppCache, and registers the **Media** tab app tile (`PSPF00014`,
  `applicationCategoryType: 65536`, `deeplinkUri: http://127.0.0.1:18183/app/index.html`).
- **Stable Pointer Launcher + Integrity Sentinel:**
  - `/index.html` — firmware-gated installer & AppCache progress page (withholds
    `manifest="/cache.appcache"` when PS5 firmware in `User-Agent` is outside
    `14.00–14.42`, with an explicit `?force=1` override).
  - `/app/index.html` — stable Media-tab pointer landing page (`deeplinkUri`
    target) that verifies `/app/complete.json` (placed **last** in `CACHE:`)
    before enabling **Run ElNino Jailbreak** (`../elnino/index.html`) or
    **Launch Payload Manager Only** (`127.0.0.1:9021/?uri=file:/...`).
  - `/elnino/*` — runtime-synced `BreadJS/elnino` mirror.
- **Error Recovery (`POST /repair`):** On AppCache `error` or integrity mismatch,
  the loopback installer stays running and offers a user-confirmed WebKit
  AppCache reset (`ApplicationCache.db*` only — never touching bookmarks or
  unrelated user data) followed by an automatic browser reopen.
- **Offline Post-JB Payload Handoff:** `payloads/*.elf` from the user's synced
  ElNino folder are staged to `/data/pspackforge_elnino/payloads/` and
  referenced via `elfldr`'s local `file:/` URI so Payload Manager launches
  without internet access.
- **Diagnostic Log:** Every step, HTTP request, firmware-gate decision, browser
  launch code, and `sceAppInstUtil*` hex return code is flushed to
  `/data/pspackforge_elnino/install.log` for easy troubleshooting on 14.xx
  consoles.

## License Separation

This standalone PS5 payload subproject (`ps5-elnino-installer/`) is licensed
under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** because
compiled `.elf` binaries link against the
[`ps5-payload-dev/sdk`](https://github.com/ps5-payload-dev/sdk) CRT (`GPL-3.0`).
See [`LICENSE`](LICENSE) in this directory.

The parent **PSPackForge Jailbreak Host** Rust/Tauri desktop application and CLI
remain cleanly separated under the **PolyForm Noncommercial License 1.0.0** and
never statically link or embed this binary — the compiled `.elf` is fetched or
located at runtime and transmitted over TCP to the PS5.

## Building & Testing

### Host Unit Tests (macOS / Linux)
```bash
make -C ps5-elnino-installer test
```

### PS5 ELF Cross-Compilation (Linux + `ps5-payload-dev/sdk`)
```bash
curl -fsSL -o /tmp/ps5-payload-sdk.zip \
  https://github.com/ps5-payload-dev/sdk/releases/latest/download/ps5-payload-sdk.zip
sudo unzip -q /tmp/ps5-payload-sdk.zip -d /opt
PS5_PAYLOAD_SDK=/opt/ps5-payload-sdk make -C ps5-elnino-installer
```

## Hardware Testing Note

PS5 14.00–14.42 Media-tab registration (`sceAppInstUtilAppInstallTitleDir` with
`sceAppInstUtilAppInstallAll` fallback + `sceSystemServiceLaunchWebBrowser`)
interacts directly with PS5 firmware internals and should be verified on target
PS5 14.xx hardware before publishing production release binaries. Check
`/data/pspackforge_elnino/install.log` over FTP/SSH for full step-by-step hex
return codes.
