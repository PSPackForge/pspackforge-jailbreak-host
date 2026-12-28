// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

//! Clean-room offline HTML5 AppCache cacher & PS5 Media-tab installer support
//! for runtime-synced ElNino (PS5 14.00–14.42+).
//!
//! **Upstream Attribution & Licensing Separation:**
//! PSPackForge does NOT bundle, vendor, or redistribute `BreadJS/elnino`
//! (<https://github.com/BreadJS/elnino>, GPL-3.0). Users sync ElNino directly
//! from upstream at runtime; this module transforms those local files on the
//! fly solely to remove dynamic cache-busting query strings (`?v=Date.now()`)
//! and generate an HTML5 AppCache manifest + stable pointer landing page +
//! completeness sentinel + local `file:/` payload handoff so the console can
//! cache and run ElNino reliably offline.

use std::fs;
use std::path::{Component, Path};

use serde::{Deserialize, Serialize};

/// Dedicated Title ID for the PSPackForge ElNino Offline Media-tab app tile.
pub const ELNINO_TILE_TITLE_ID: &str = "PSPF00014";

/// Dedicated loopback HTTP port used by `PSPackForge-ElNino-Installer.elf`
/// while caching ElNino into PS5 WebKit AppCache (distinct from 18181/18182/18183).
pub const ELNINO_LOOPBACK_PORT: u16 = 17773;

/// Supported PS5 firmware bounds encoded as `major * 100 + minor` (14.00–14.42).
pub const ELNINO_FW_MIN: u16 = 1400;
pub const ELNINO_FW_MAX: u16 = 1442;

/// Schema version embedded in `cache.appcache` and `complete.json`.
pub const ELNINO_OFFLINE_SCHEMA: &str = "pspf-elnino-offline-v2";

/// Fixed NUL-padded ASCII configuration slot inside `PSPackForge-ElNino-Installer.elf`
/// patched in-memory right before streaming the ELF to the PS5.
pub const ELNINO_INSTALLER_HOST_SENTINEL: &[u8] = b"PSPF_ELNINO_HOST_URL=";
pub const ELNINO_INSTALLER_HOST_SLOT_LEN: usize = 256;

/// On-PS5 directory where `PSPackForge-ElNino-Installer.elf` stages offline
/// post-jailbreak payloads (e.g., Payload Manager) so `elfldr` can launch them
/// via `file:/` without internet access.
pub const ELNINO_LOCAL_PAYLOADS_DIR: &str = "/data/pspackforge_elnino/payloads";

/// Original Enyutech LLC / PSPackForge × BreadJS ElNino 512x512 Media-tab tile artwork.
pub const ELNINO_TILE_ICON_PNG: &[u8] = include_bytes!("assets/elnino_tile_icon.png");
/// Master vector SVG source for the ElNino Offline Installer emblem (BreadJS × PSPackForge).
pub const ELNINO_TILE_ICON_SVG: &str = include_str!("assets/elnino_tile_icon.svg");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ElNinoBundleEntry {
    /// Relative POSIX path under the synced `elnino/` directory (e.g. `src/main.js`).
    pub path: String,
    /// `"www"` for browser/AppCache assets or `"payload"` for `payloads/*.elf`
    /// staged to `/data/pspackforge_elnino/payloads/` for offline `elfldr` `file:/` launch.
    pub kind: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElNinoOfflineBundle {
    pub title_id: String,
    pub app_title: String,
    pub loopback_port: u16,
    pub elnino_version: String,
    pub upstream_repo: String,
    pub upstream_license: String,
    pub attribution: String,
    pub files: Vec<ElNinoBundleEntry>,
}

/// Parses a PlayStation 5 firmware version (`PlayStation 5/XX.YY`) from an HTTP
/// `User-Agent` header into `(major * 100 + minor, formatted_string)`.
pub fn parse_ps5_fw_from_ua(user_agent: &str) -> Option<(u16, String)> {
    let marker = "PlayStation 5/";
    let idx = user_agent.find(marker)?;
    let rest = &user_agent[idx + marker.len()..];
    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let mut parts = token.split('.');
    let major: u16 = parts.next()?.parse().ok()?;
    let minor_str = parts.next()?;
    let minor: u16 = minor_str.parse().ok()?;
    if major > 99 || minor > 99 {
        return None;
    }
    let code = major.saturating_mul(100).saturating_add(minor);
    Some((code, format!("{major}.{minor:02}")))
}

/// Returns `true` when `fw_code` (`major * 100 + minor`) lies within ElNino's
/// supported PS5 firmware window (`14.00–14.42`).
pub fn is_ps5_fw_supported(fw_code: u16) -> bool {
    (ELNINO_FW_MIN..=ELNINO_FW_MAX).contains(&fw_code)
}

/// Validates and normalizes a relative POSIX path inside `elnino/` (rejects `..`,
/// absolute paths, backslashes, and control characters).
pub fn sanitize_relative_path(raw: &str) -> Option<String> {
    let trimmed = raw.split('?').next().unwrap_or("").trim_start_matches('/');
    if trimmed.is_empty() || trimmed.contains('\\') || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_str()?;
                if s.is_empty() || s.starts_with('.') {
                    return None;
                }
                parts.push(s);
            }
            _ => return None,
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

/// Deterministically enumerates all synced ElNino files for offline caching.
pub fn collect_elnino_files(elnino_dir: &Path) -> Result<Vec<ElNinoBundleEntry>, String> {
    if !elnino_dir.is_dir() {
        return Err("ElNino directory does not exist. Sync ElNino first.".to_string());
    }
    let mut entries = Vec::new();
    walk_dir_recursive(elnino_dir, elnino_dir, &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    if !entries.iter().any(|e| e.path == "index.html") {
        return Err("Synced ElNino directory is missing index.html. Re-sync ElNino.".to_string());
    }
    Ok(entries)
}

/// Finds the basename of the synced Payload Manager ELF (e.g. `pldmgr_v0.6.6.elf`)
/// for direct offline `elfldr` `file:/` launching from the pointer landing page.
pub fn detect_payload_manager_filename(entries: &[ElNinoBundleEntry]) -> Option<String> {
    let preferred = entries
        .iter()
        .filter(|e| e.kind == "payload")
        .filter_map(|e| e.path.rsplit('/').next())
        .find(|name| name.to_ascii_lowercase().contains("pldmgr"));
    if let Some(name) = preferred {
        return Some(name.to_string());
    }
    entries
        .iter()
        .filter(|e| e.kind == "payload")
        .filter_map(|e| e.path.rsplit('/').next())
        .next()
        .map(|s| s.to_string())
}

fn walk_dir_recursive(
    root: &Path,
    dir: &Path,
    out: &mut Vec<ElNinoBundleEntry>,
) -> Result<(), String> {
    let read_dir = fs::read_dir(dir)
        .map_err(|e| format!("Failed reading {}: {e}", dir.display()))?;
    for entry in read_dir {
        let entry = entry.map_err(|e| format!("Directory entry error: {e}"))?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let meta = entry
            .metadata()
            .map_err(|e| format!("Metadata error for {}: {e}", path.display()))?;
        if meta.is_dir() {
            walk_dir_recursive(root, &path, out)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| format!("Path strip error: {e}"))?;
            let rel_posix = rel
                .components()
                .filter_map(|c| match c {
                    Component::Normal(s) => s.to_str(),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("/");
            if rel_posix.is_empty() {
                continue;
            }
            let kind = if rel_posix.starts_with("payloads/") && rel_posix.ends_with(".elf") {
                "payload".to_string()
            } else {
                "www".to_string()
            };
            out.push(ElNinoBundleEntry {
                path: rel_posix,
                kind,
                size: meta.len(),
            });
        }
    }
    Ok(())
}

/// Builds the JSON bundle description consumed by `PSPackForge-ElNino-Installer.elf`
/// over LAN HTTP (`GET /pspf-offline/bundle.json`).
pub fn build_offline_bundle_manifest(
    elnino_dir: &Path,
    version: &str,
) -> Result<ElNinoOfflineBundle, String> {
    let files = collect_elnino_files(elnino_dir)?;
    Ok(ElNinoOfflineBundle {
        title_id: ELNINO_TILE_TITLE_ID.to_string(),
        app_title: "ElNino Offline".to_string(),
        loopback_port: ELNINO_LOOPBACK_PORT,
        elnino_version: version.to_string(),
        upstream_repo: "https://github.com/BreadJS/elnino".to_string(),
        upstream_license: "GPL-3.0".to_string(),
        attribution: "ElNino exploit chain by BreadJS, Ascend & GK1899 (github.com/BreadJS/elnino, GPL-3.0); offline cacher & Media app installer by PSPackForge (pspackforge.com).".to_string(),
        files,
    })
}

/// Builds the JSON integrity sentinel placed LAST in `CACHE:` so both the
/// installer progress page and the homescreen pointer landing page can prove
/// AppCache finished downloading every file without truncation.
pub fn build_complete_sentinel_json(version: &str, www_file_count: usize) -> String {
    serde_json::json!({
        "ok": true,
        "schema": ELNINO_OFFLINE_SCHEMA,
        "titleId": ELNINO_TILE_TITLE_ID,
        "version": version,
        "fileCount": www_file_count,
    })
    .to_string()
}

/// Generates an HTML5 `CACHE MANIFEST` for offline WebKit caching.
///
/// Layout (for `base_prefix = ""` on PS5 loopback `127.0.0.1:17773`, or
/// `base_prefix = "/offline"` on PC host):
/// - `{base}/index.html`         — installer & progress page
/// - `{base}/app/index.html`     — stable homescreen pointer landing page (`deeplinkUri`)
/// - `{base}/elnino/<file>`      — runtime-synced `BreadJS/elnino` mirror
/// - `{base}/app/complete.json`  — integrity sentinel (ALWAYS LAST in `CACHE:`)
pub fn build_appcache_manifest(
    entries: &[ElNinoBundleEntry],
    version: &str,
    base_prefix: &str,
) -> String {
    let base = base_prefix.trim_end_matches('/');
    let mut out = String::with_capacity(2048);
    out.push_str("CACHE MANIFEST\n");
    out.push_str("# PSPackForge ElNino Offline Cache (Clean-Room Cacher/Installer)\n");
    out.push_str("# Exploit Chain Attribution: ElNino by BreadJS, Ascend & GK1899\n");
    out.push_str("# Upstream Repository: https://github.com/BreadJS/elnino (GPL-3.0)\n");
    out.push_str(&format!("# ElNino Version: {version}\n"));
    out.push_str(&format!("# Offline Cache Schema: {ELNINO_OFFLINE_SCHEMA}\n\n"));
    out.push_str("CACHE:\n");
    out.push_str(&format!("{base}/index.html\n"));
    out.push_str(&format!("{base}/app/index.html\n"));
    for entry in entries {
        if entry.kind == "www" {
            out.push_str(&format!("{base}/elnino/{}\n", entry.path));
        }
    }
    // Integrity sentinel MUST be the final entry in CACHE: so its presence proves
    // WebKit finished caching the entire tree.
    out.push_str(&format!("{base}/app/complete.json\n"));
    out.push_str("\nNETWORK:\n*\n");
    out
}

/// Transforms `BreadJS/elnino`'s `index.html` on the fly for offline HTML5 AppCache:
/// 1. Removes `<meta http-equiv="Cache-Control" ...>` (`no-store` breaks AppCache).
/// 2. Optionally adds `manifest="<href>"` onto `<html>`.
/// 3. Neutralizes `const cacheBust = '?v=' + Date.now();` so `src/main.js` hits AppCache.
/// 4. Disables the online `https://breadjs.github.io/...` fallback so offline execution
///    never stalls on external DNS/TLS.
/// 5. Preserves all upstream ElNino credits (`BreadJS`, `Ascend`, `GK1899`) and adds
///    a clear PSPackForge offline-cacher attribution footer + quick "Back to Launcher" link.
pub fn transform_elnino_index_html(
    raw: &str,
    manifest_href: Option<&str>,
    disable_remote_fallback: bool,
) -> String {
    let mut html = raw.to_string();

    // 1. Remove no-store Cache-Control meta tag if present.
    let lower = html.to_ascii_lowercase();
    if let Some(meta_pos) = lower.find("http-equiv=\"cache-control\"") {
        if let Some(tag_start) = html[..meta_pos].rfind("<meta") {
            if let Some(tag_end_rel) = html[meta_pos..].find('>') {
                let tag_end = meta_pos + tag_end_rel + 1;
                html.replace_range(tag_start..tag_end, "");
            }
        }
    }

    // 2. Inject manifest attribute onto <html ...> if requested and not already present.
    if let Some(href) = manifest_href {
        let lower_now = html.to_ascii_lowercase();
        if let Some(html_pos) = lower_now.find("<html") {
            if let Some(gt_rel) = html[html_pos..].find('>') {
                let open_tag = &html[html_pos..html_pos + gt_rel];
                if !open_tag.to_ascii_lowercase().contains("manifest=") {
                    let insert_at = html_pos + gt_rel;
                    html.insert_str(insert_at, &format!(" manifest=\"{href}\""));
                }
            }
        }
    }

    // 3. Neutralize dynamic ?v=Date.now() cache-buster in index.html bootstrapper.
    html = html
        .replace("const cacheBust = '?v=' + Date.now();", "const cacheBust = '';")
        .replace("const cacheBust = \"?v=\" + Date.now();", "const cacheBust = '';")
        .replace("'?v=' + Date.now()", "''")
        .replace("\"?v=\" + Date.now()", "''");

    // 4. Disable online GitHub Pages fallback in offline mode.
    if disable_remote_fallback {
        html = html.replace(
            "load('src/main.js', function () {\n          load(FALLBACK);\n        });",
            "load('src/main.js');",
        );
        html = html.replace(
            "load('src/main.js', function () {\r\n          load(FALLBACK);\r\n        });",
            "load('src/main.js');",
        );
        html = html.replace("https://breadjs.github.io/elnino/src/main.js", "src/main.js");
    }

    // 5. Append clean, respectful offline cacher + upstream attribution footer
    //    with a safe recovery link back to the stable pointer landing page.
    let footer = concat!(
        "\n    <footer style=\"max-width:920px;margin:18px auto 0;padding:10px 14px;",
        "border-top:1px solid rgba(148,163,184,.2);font:12px/1.5 system-ui,-apple-system,sans-serif;",
        "color:#94a3b8;display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:8px;\">",
        "<span>Offline cache &amp; Media app installer by <strong style=\"color:#22d3ee\">PSPackForge</strong> (pspackforge.com)</span>",
        "<span>Exploit chain: <strong style=\"color:#e2e8f0\">ElNino</strong> by BreadJS, Ascend &amp; GK1899 (github.com/BreadJS/elnino · GPL-3.0)</span>",
        "<a href=\"../app/index.html\" style=\"color:#67e8f9;text-decoration:none;font-weight:700;border:1px solid rgba(34,211,238,.35);padding:3px 9px;border-radius:8px;\">Back to Launcher</a>",
        "</footer>\n"
    );
    if let Some(pos) = html.rfind("</main>") {
        html.insert_str(pos, footer);
    } else if let Some(pos) = html.rfind("</body>") {
        html.insert_str(pos, footer);
    } else {
        html.push_str(footer);
    }

    html
}

/// Transforms `BreadJS/elnino`'s `src/main.js` on the fly for offline HTML5 AppCache:
/// 1. Stabilizes `CACHE_TAG` and strips `?v=...` query strings in `load_script(src)`
///    (covering both `src/main.js` and `src/native/boot.js` dynamic loads).
/// 2. When `local_payload_dir` is `Some(...)`, rewrites the online `raw.githubusercontent.com`
///    Payload Manager URL to a local `file:/data/pspackforge_elnino/payloads/<name>.elf` URI
///    so `elfldr` launches Payload Manager completely offline without internet.
pub fn transform_elnino_main_js(raw: &str, local_payload_dir: Option<&str>) -> String {
    let mut js = raw.to_string();

    js = js
        .replace(
            "const CACHE_TAG = String(Date.now());",
            "const CACHE_TAG = 'offline';",
        )
        .replace(
            "script.src = src.includes('?') ? src : `${src}?v=${CACHE_TAG}`;",
            "script.src = src.split('?')[0];",
        )
        .replace(
            "script.src = src.indexOf('?') !== -1 ? src : `${src}?v=${CACHE_TAG}`;",
            "script.src = src.split('?')[0];",
        );

    if let Some(payload_dir) = local_payload_dir {
        let dir = payload_dir.trim_end_matches('/');
        let needle = "https://raw.githubusercontent.com/BreadJS/elnino/main/payloads/";
        js = js.replace(needle, &format!("file:{dir}/"));
    }

    js
}

/// Clean-room PSPackForge stable homescreen pointer landing page served at
/// `/app/index.html` (`deeplinkUri` target of the PS5 Media-tab tile `PSPF00014`).
///
/// Before allowing the user to trigger WebKit memory corruption, this page
/// fetches `complete.json` (the final entry in `CACHE:`) to verify the offline
/// AppCache is 100% intact, then presents DualSense-friendly actions:
/// - **Run ElNino Jailbreak** (`../elnino/index.html`)
/// - **Launch Payload Manager Only** (via `127.0.0.1:9021/?uri=file:/...` when already jailbroken)
pub fn render_pointer_landing_html(
    version: &str,
    total_files: usize,
    manifest_href: &str,
    elnino_entry_href: &str,
    pldmgr_local_uri: Option<&str>,
) -> String {
    let escaped_ver = escape_html(version);
    let escaped_entry = escape_html(elnino_entry_href);
    let pldmgr_href_js = match pldmgr_local_uri {
        Some(uri) => format!(
            "'http://127.0.0.1:9021/?uri=' + encodeURIComponent('{}')",
            escape_js_single(uri)
        ),
        None => "null".to_string(),
    };
    format!(
        r#"<!doctype html>
<html lang="en" manifest="{manifest_href}">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>ElNino Offline · PSPackForge Launcher</title>
  <style>
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      min-height: 100vh;
      display: flex;
      align-items: center;
      justify-content: center;
      background: radial-gradient(circle at 20% 15%, #0e243d 0%, #070d1c 58%, #040711 100%);
      color: #f8fafc;
      font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
      padding: 24px;
    }}
    .card {{
      width: 100%;
      max-width: 700px;
      background: rgba(15, 23, 42, 0.94);
      border: 1px solid rgba(34, 211, 238, 0.3);
      border-radius: 22px;
      padding: 30px 32px;
      box-shadow: 0 26px 64px rgba(0, 0, 0, 0.58);
    }}
    .badge-row {{ display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 16px; }}
    .badge {{
      display: inline-block;
      padding: 4px 10px;
      border-radius: 999px;
      font-size: 12px;
      font-weight: 700;
      letter-spacing: 0.04em;
      background: rgba(6, 182, 212, 0.16);
      color: #67e8f9;
      border: 1px solid rgba(34, 211, 238, 0.38);
    }}
    .badge.indigo {{
      background: rgba(99, 102, 241, 0.2);
      color: #c7d2fe;
      border-color: rgba(129, 140, 248, 0.38);
    }}
    .badge.ok {{
      background: rgba(16, 185, 129, 0.18);
      color: #6ee7b7;
      border-color: rgba(52, 211, 153, 0.42);
    }}
    .badge.err {{
      background: rgba(239, 68, 68, 0.18);
      color: #fca5a5;
      border-color: rgba(248, 113, 113, 0.45);
    }}
    .hero-head {{ display: flex; align-items: center; gap: 18px; margin-bottom: 18px; }}
    .hero-icon {{
      width: 80px;
      height: 80px;
      flex-shrink: 0;
      border-radius: 18px;
      overflow: hidden;
      box-shadow: 0 12px 28px rgba(6, 182, 212, 0.28);
    }}
    .hero-icon svg {{ width: 100%; height: 100%; display: block; }}
    h1 {{ margin: 0 0 6px; font-size: 28px; font-weight: 800; letter-spacing: -0.02em; }}
    .sub {{ margin: 0; color: #94a3b8; font-size: 14px; line-height: 1.5; }}
    .check-box {{
      margin-top: 16px;
      padding: 13px 16px;
      border-radius: 14px;
      background: rgba(2, 6, 23, 0.82);
      border: 1px solid rgba(148, 163, 184, 0.2);
      font-size: 13px;
      line-height: 1.5;
      color: #cbd5e1;
    }}
    .check-box.ready {{ border-color: rgba(52, 211, 153, 0.45); }}
    .check-box.failed {{ border-color: rgba(248, 113, 113, 0.55); color: #fecaca; }}
    .actions {{ margin-top: 22px; display: flex; flex-wrap: wrap; gap: 12px; }}
    button, a.btn {{
      appearance: none;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 8px;
      border: 2px solid rgba(34, 211, 238, 0.55);
      background: #06b6d4;
      color: #020617;
      font-weight: 800;
      font-size: 15px;
      padding: 13px 22px;
      border-radius: 12px;
      cursor: pointer;
      text-decoration: none;
      transition: transform 120ms ease, box-shadow 120ms ease;
    }}
    button:focus, a.btn:focus {{
      outline: none;
      box-shadow: 0 0 0 3px #f8fafc, 0 0 0 6px #06b6d4;
      transform: translateY(-1px);
    }}
    button[disabled] {{
      opacity: 0.45;
      cursor: not-allowed;
      transform: none;
    }}
    button.sec, a.btn.sec {{
      background: rgba(30, 41, 59, 0.95);
      color: #f1f5f9;
      border-color: rgba(148, 163, 184, 0.35);
    }}
    .credit {{
      margin-top: 22px;
      padding-top: 14px;
      border-top: 1px solid rgba(148, 163, 184, 0.18);
      font-size: 12px;
      color: #94a3b8;
      line-height: 1.55;
    }}
    .credit strong {{ color: #e2e8f0; }}
  </style>
</head>
<body>
  <main class="card">
    <div class="badge-row">
      <span class="badge">PSPackForge Offline Launcher</span>
      <span class="badge indigo">PS5 14.00–14.42 · {ELNINO_TILE_TITLE_ID}</span>
      <span class="badge">ElNino {escaped_ver}</span>
      <span id="integrity-badge" class="badge">Verifying Cache…</span>
    </div>

    <div class="hero-head">
      <div class="hero-icon">{ELNINO_TILE_ICON_SVG}</div>
      <div>
        <h1>ElNino Offline</h1>
        <p class="sub">
          Offline Media-tab launcher for <strong>BreadJS/elnino</strong>. Press
          <strong>Run ElNino Jailbreak</strong> to start the exploit chain, or launch
          <strong>Payload Manager</strong> directly if this PS5 is already jailbroken.
        </p>
      </div>
    </div>

    <div id="check-box" class="check-box">
      Checking offline cache integrity marker (<code>complete.json</code>)…
    </div>

    <div class="actions">
      <button id="launch-elnino" type="button" disabled>Run ElNino Jailbreak</button>
      <button id="launch-pldmgr" class="sec" type="button" style="display:none">Launch Payload Manager Only</button>
    </div>

    <div class="credit">
      <strong>Upstream Attribution:</strong> Exploit chain powered by <strong>ElNino</strong>
      by <strong>BreadJS</strong>, <strong>Ascend</strong> &amp; <strong>GK1899</strong>
      (github.com/BreadJS/elnino · GPL-3.0). PSPackForge (pspackforge.com · Enyutech LLC)
      provides only this clean-room offline cacher, launcher &amp; Media-tab installer.
    </div>
  </main>

  <script>
    (function () {{
      var expectedVersion = '{escaped_ver}';
      var expectedFiles = {total_files};
      var elninoHref = '{escaped_entry}';
      var pldmgrHref = {pldmgr_href_js};

      var badgeEl = document.getElementById('integrity-badge');
      var boxEl = document.getElementById('check-box');
      var launchBtn = document.getElementById('launch-elnino');
      var pldmgrBtn = document.getElementById('launch-pldmgr');

      if (pldmgrHref) {{
        pldmgrBtn.style.display = 'inline-flex';
        pldmgrBtn.onclick = function () {{
          window.location.href = pldmgrHref;
        }};
      }}

      launchBtn.onclick = function () {{
        if (launchBtn.disabled) return;
        launchBtn.disabled = true;
        launchBtn.textContent = 'Starting ElNino…';
        window.location.href = elninoHref;
      }};

      function markFailed(reason) {{
        badgeEl.className = 'badge err';
        badgeEl.textContent = 'Incomplete Cache';
        boxEl.className = 'check-box failed';
        boxEl.textContent =
          'Offline cache integrity check failed (' + reason + '). ' +
          'Launch blocked to prevent partial-cache instability. Re-run Install ElNino Offline App ' +
          'from PSPackForge Jailbreak Host to repair.';
        launchBtn.disabled = true;
      }}

      function markReady(meta) {{
        badgeEl.className = 'badge ok';
        badgeEl.textContent = 'Cache Verified';
        boxEl.className = 'check-box ready';
        var count = (meta && typeof meta.fileCount === 'number') ? meta.fileCount : expectedFiles;
        boxEl.textContent =
          'Offline cache verified (' + count + ' web files · ElNino ' + expectedVersion +
          '). Ready for 100% offline execution with no PC, DNS, or internet required.';
        launchBtn.disabled = false;
        try {{ launchBtn.focus(); }} catch (ignore) {{}}
      }}

      var xhr = new XMLHttpRequest();
      xhr.open('GET', 'complete.json', true);
      xhr.onreadystatechange = function () {{
        if (xhr.readyState !== 4) return;
        if (xhr.status !== 200 && xhr.status !== 0) {{
          markFailed('HTTP ' + xhr.status);
          return;
        }}
        try {{
          var data = JSON.parse(xhr.responseText || '{{}}');
          if (data && data.ok === true && data.version === expectedVersion) {{
            markReady(data);
          }} else {{
            markFailed('version mismatch');
          }}
        }} catch (e) {{
          markFailed('corrupt sentinel JSON');
        }}
      }};
      xhr.onerror = function () {{
        markFailed('complete.json missing from AppCache');
      }};
      xhr.send(null);
    }})();
  </script>
</body>
</html>
"#
    )
}

/// Clean-room PSPackForge HTML5 AppCache installer & progress UI served at
/// `http://127.0.0.1:17773/` by `PSPackForge-ElNino-Installer.elf` (or at
/// `/offline/` on the PC host).
///
/// Features:
/// - Optional PS5 firmware range gate (`blocked_fw`): omits `manifest="..."` on
///   unsupported firmwares outside `14.00–14.42` before WebKit starts caching.
/// - Verifies `complete_href` (`/app/complete.json`, last entry in `CACHE:`)
///   before posting `POST /install` to register the PS5 Media-tab tile.
/// - Offers user-confirmed WebKit AppCache reset & automatic browser reopen
///   (`POST /repair`) when AppCache reports an error or incomplete cache.
pub fn render_installer_progress_html(
    version: &str,
    total_files: usize,
    manifest_href: &str,
    pointer_entry_href: &str,
    complete_href: &str,
    auto_post_install: bool,
    blocked_fw: Option<&str>,
) -> String {
    let escaped_ver = escape_html(version);
    let escaped_complete = escape_js_single(complete_href);
    let post_install_js = if auto_post_install { "true" } else { "false" };
    let manifest_attr = if blocked_fw.is_some() {
        String::new()
    } else {
        format!(" manifest=\"{manifest_href}\"")
    };
    let blocked_fw_js = match blocked_fw {
        Some(fw) => format!("'{}'", escape_js_single(fw)),
        None => "null".to_string(),
    };
    format!(
        r#"<!doctype html>
<html lang="en"{manifest_attr}>
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>PSPackForge · ElNino Offline Installer</title>
  <style>
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      min-height: 100vh;
      display: flex;
      align-items: center;
      justify-content: center;
      background: radial-gradient(circle at 20% 15%, #0e243d 0%, #070d1c 58%, #040711 100%);
      color: #f8fafc;
      font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
      padding: 24px;
    }}
    .card {{
      width: 100%;
      max-width: 680px;
      background: rgba(15, 23, 42, 0.92);
      border: 1px solid rgba(34, 211, 238, 0.28);
      border-radius: 20px;
      padding: 28px 30px;
      box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55);
    }}
    .badge-row {{ display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 14px; }}
    .badge {{
      display: inline-block;
      padding: 4px 10px;
      border-radius: 999px;
      font-size: 12px;
      font-weight: 700;
      letter-spacing: 0.04em;
      background: rgba(6, 182, 212, 0.16);
      color: #67e8f9;
      border: 1px solid rgba(34, 211, 238, 0.35);
    }}
    .badge.indigo {{
      background: rgba(99, 102, 241, 0.18);
      color: #c7d2fe;
      border-color: rgba(129, 140, 248, 0.35);
    }}
    .hero-head {{ display: flex; align-items: center; gap: 16px; margin-bottom: 16px; }}
    .hero-icon {{ width: 72px; height: 72px; flex-shrink: 0; border-radius: 16px; overflow: hidden; box-shadow: 0 10px 26px rgba(6, 182, 212, 0.25); }}
    .hero-icon svg {{ width: 100%; height: 100%; display: block; }}
    h1 {{ margin: 0 0 6px; font-size: 26px; font-weight: 800; letter-spacing: -0.02em; }}
    .sub {{ margin: 0; color: #94a3b8; font-size: 14px; line-height: 1.5; }}
    .warn-box {{
      display: none;
      margin-top: 14px;
      padding: 14px 16px;
      border-radius: 12px;
      background: rgba(127, 29, 29, 0.38);
      border: 1px solid rgba(248, 113, 113, 0.55);
      color: #fecaca;
      font-size: 13px;
      line-height: 1.5;
    }}
    .repair-box {{
      display: none;
      margin-top: 14px;
      padding: 14px 16px;
      border-radius: 12px;
      background: rgba(120, 53, 15, 0.36);
      border: 1px solid rgba(251, 191, 36, 0.5);
      color: #fde68a;
      font-size: 13px;
      line-height: 1.5;
    }}
    .bar-wrap {{
      width: 100%;
      height: 14px;
      margin-top: 16px;
      border-radius: 999px;
      background: rgba(30, 41, 59, 0.95);
      overflow: hidden;
      border: 1px solid rgba(148, 163, 184, 0.2);
    }}
    .bar {{
      height: 100%;
      width: 0%;
      background: linear-gradient(90deg, #06b6d4, #6366f1);
      transition: width 160ms ease;
    }}
    .status-row {{
      display: flex;
      justify-content: space-between;
      align-items: center;
      margin-top: 12px;
      font-size: 14px;
    }}
    #status {{ font-weight: 700; color: #e2e8f0; }}
    #pct {{ font-family: ui-monospace, SFMono-Regular, monospace; color: #22d3ee; font-weight: 700; }}
    .log {{
      margin-top: 16px;
      padding: 12px 14px;
      border-radius: 12px;
      background: rgba(2, 6, 23, 0.85);
      border: 1px solid rgba(148, 163, 184, 0.16);
      font-family: ui-monospace, SFMono-Regular, monospace;
      font-size: 12px;
      color: #cbd5e1;
      max-height: 160px;
      overflow-y: auto;
      white-space: pre-wrap;
    }}
    .actions {{ margin-top: 18px; display: flex; flex-wrap: wrap; gap: 10px; }}
    button, a.btn {{
      appearance: none;
      border: 1px solid rgba(34, 211, 238, 0.45);
      background: #06b6d4;
      color: #020617;
      font-weight: 800;
      font-size: 14px;
      padding: 10px 16px;
      border-radius: 10px;
      cursor: pointer;
      text-decoration: none;
    }}
    button.sec, a.btn.sec {{
      background: rgba(30, 41, 59, 0.9);
      color: #e2e8f0;
      border-color: rgba(148, 163, 184, 0.3);
    }}
    button.warn {{
      background: #f59e0b;
      color: #020617;
      border-color: rgba(251, 191, 36, 0.65);
    }}
    .credit {{
      margin-top: 20px;
      padding-top: 14px;
      border-top: 1px solid rgba(148, 163, 184, 0.18);
      font-size: 12px;
      color: #94a3b8;
      line-height: 1.5;
    }}
    .credit strong {{ color: #e2e8f0; }}
  </style>
</head>
<body>
  <main class="card">
    <div class="badge-row">
      <span class="badge">PSPackForge Offline Cacher</span>
      <span class="badge indigo">PS5 14.00–14.42 · Title {ELNINO_TILE_TITLE_ID}</span>
      <span class="badge">ElNino {escaped_ver}</span>
    </div>
    <div class="hero-head">
      <div class="hero-icon">{ELNINO_TILE_ICON_SVG}</div>
      <div>
        <h1>ElNino Offline Installer</h1>
        <p class="sub">
          Caching your runtime-synced <strong>BreadJS/elnino</strong> files directly into PS5 WebKit
          AppCache so you can launch ElNino straight from the <strong>Media</strong> tab with no PC,
          DNS, or internet required.
        </p>
      </div>
    </div>

    <div id="fw-warn" class="warn-box"></div>
    <div id="repair-box" class="repair-box">
      <strong>PS5 WebKit AppCache stalled or failed verification.</strong><br />
      Stale or interrupted AppCache databases can prevent clean offline installs.
      Confirm below to reset this PS5 user's WebKit AppCache and reopen the browser automatically.
      <div class="actions" style="margin-top:10px">
        <button id="confirm-repair" class="warn" type="button">Confirm Reset WebKit Cache &amp; Retry</button>
      </div>
    </div>

    <div class="bar-wrap"><div id="bar" class="bar"></div></div>
    <div class="status-row">
      <span id="status">Initializing PS5 WebKit AppCache…</span>
      <span id="pct">0%</span>
    </div>
    <pre id="log" class="log"></pre>

    <div class="actions">
      <a class="btn" id="open-app" href="{pointer_entry_href}" style="display:none">Open ElNino Offline Launcher</a>
      <button class="sec" id="retry-install" type="button" style="display:none">Register Media Tile Again</button>
      <a class="btn sec" id="force-cache" href="?force=1" style="display:none">Override Firmware Check</a>
    </div>

    <div class="credit">
      <strong>Upstream Attribution:</strong> Exploit chain powered by <strong>ElNino</strong>
      by <strong>BreadJS</strong>, <strong>Ascend</strong> &amp; <strong>GK1899</strong>
      (github.com/BreadJS/elnino · GPL-3.0). PSPackForge (pspackforge.com · Enyutech LLC)
      provides only this clean-room offline cacher &amp; Media-tab installer.
    </div>
  </main>

  <script>
    (function () {{
      var bar = document.getElementById('bar');
      var statusEl = document.getElementById('status');
      var pctEl = document.getElementById('pct');
      var logEl = document.getElementById('log');
      var openBtn = document.getElementById('open-app');
      var retryBtn = document.getElementById('retry-install');
      var fwWarnEl = document.getElementById('fw-warn');
      var forceBtn = document.getElementById('force-cache');
      var repairBox = document.getElementById('repair-box');
      var confirmRepairBtn = document.getElementById('confirm-repair');

      var autoInstall = {post_install_js};
      var totalHint = {total_files};
      var expectedVersion = '{escaped_ver}';
      var completeHref = '{escaped_complete}';
      var blockedFw = window.__PSPF_FW_BLOCKED || {blocked_fw_js};
      var installSent = false;
      var repairSent = false;

      function addLog(msg) {{
        logEl.textContent += (logEl.textContent ? '\n' : '') + msg;
        logEl.scrollTop = logEl.scrollHeight;
      }}
      function setProgress(pct, label) {{
        var clamped = Math.max(0, Math.min(100, Math.round(pct)));
        bar.style.width = clamped + '%';
        pctEl.textContent = clamped + '%';
        if (label) statusEl.textContent = label;
      }}

      if (blockedFw) {{
        setProgress(0, 'Caching blocked: PS5 firmware ' + blockedFw + ' is outside 14.00–14.42.');
        fwWarnEl.style.display = 'block';
        fwWarnEl.textContent =
          'Detected PS5 firmware ' + blockedFw + '. ElNino targets PS5 14.00–14.42, so the AppCache ' +
          'manifest was withheld to protect your browser cache. If BreadJS added support for your ' +
          'firmware, use Override Firmware Check below.';
        forceBtn.style.display = 'inline-block';
        addLog('[PSPackForge] Firmware gate blocked manifest for PS5/' + blockedFw);
        return;
      }}

      function showRepairOption(reason) {{
        addLog('[PSPackForge] Cache recovery available: ' + reason);
        if (autoInstall) {{
          repairBox.style.display = 'block';
        }}
      }}

      confirmRepairBtn.onclick = function () {{
        if (repairSent) return;
        repairSent = true;
        confirmRepairBtn.disabled = true;
        confirmRepairBtn.textContent = 'Clearing WebKit Cache…';
        addLog('[PSPackForge] POST /repair -> clearing foreground user WebKit AppCache…');
        var xhr = new XMLHttpRequest();
        xhr.open('POST', '/repair', true);
        xhr.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
        xhr.onreadystatechange = function () {{
          if (xhr.readyState !== 4) return;
          if (xhr.status >= 200 && xhr.status < 300) {{
            setProgress(0, 'WebKit AppCache cleared — reopening browser to retry…');
            addLog('[PSPackForge] /repair OK: ' + (xhr.responseText || 'reopening'));
          }} else {{
            repairSent = false;
            confirmRepairBtn.disabled = false;
            confirmRepairBtn.textContent = 'Confirm Reset WebKit Cache & Retry';
            addLog('[PSPackForge] /repair failed (HTTP ' + xhr.status + '): ' + (xhr.responseText || ''));
          }}
        }};
        xhr.onerror = function () {{
          repairSent = false;
          confirmRepairBtn.disabled = false;
          confirmRepairBtn.textContent = 'Confirm Reset WebKit Cache & Retry';
          addLog('[PSPackForge] Could not reach loopback /repair endpoint.');
        }};
        xhr.send('confirm=1');
      }};

      function registerMediaTile() {{
        if (!autoInstall) {{
          setProgress(100, 'ElNino cached & verified in WebKit AppCache — ready offline!');
          openBtn.style.display = 'inline-block';
          return;
        }}
        if (installSent) return;
        installSent = true;
        setProgress(98, 'Registering ElNino Offline app tile in PS5 Media tab…');
        addLog('[PSPackForge] POST /install -> registering {ELNINO_TILE_TITLE_ID}');
        var xhr = new XMLHttpRequest();
        xhr.open('POST', '/install', true);
        xhr.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
        xhr.onreadystatechange = function () {{
          if (xhr.readyState !== 4) return;
          if (xhr.status >= 200 && xhr.status < 300) {{
            setProgress(100, 'Installed! Reboot PS5 once, then launch ElNino Offline from Media.');
            addLog('[PSPackForge] Media-tab app installed: ' + (xhr.responseText || 'OK'));
            openBtn.style.display = 'inline-block';
          }} else {{
            installSent = false;
            setProgress(95, 'Cached, but Media-tab registration returned HTTP ' + xhr.status);
            addLog('[PSPackForge] /install error (' + xhr.status + '): ' + (xhr.responseText || ''));
            retryBtn.style.display = 'inline-block';
            openBtn.style.display = 'inline-block';
          }}
        }};
        xhr.onerror = function () {{
          installSent = false;
          addLog('[PSPackForge] Could not reach loopback /install endpoint.');
          retryBtn.style.display = 'inline-block';
          openBtn.style.display = 'inline-block';
        }};
        xhr.send('version=' + encodeURIComponent(expectedVersion));
      }}

      function verifySentinelThenInstall() {{
        setProgress(96, 'Verifying AppCache completeness marker (complete.json)…');
        addLog('[PSPackForge] GET ' + completeHref);
        var xhr = new XMLHttpRequest();
        xhr.open('GET', completeHref, true);
        xhr.onreadystatechange = function () {{
          if (xhr.readyState !== 4) return;
          if (xhr.status !== 200 && xhr.status !== 0) {{
            setProgress(0, 'Cache integrity check failed (HTTP ' + xhr.status + ').');
            showRepairOption('complete.json HTTP ' + xhr.status);
            return;
          }}
          try {{
            var data = JSON.parse(xhr.responseText || '{{}}');
            if (data && data.ok === true && data.version === expectedVersion) {{
              addLog('[PSPackForge] Integrity sentinel verified (' + data.fileCount + ' web files).');
              registerMediaTile();
            }} else {{
              setProgress(0, 'Cache integrity mismatch — partial or stale cache detected.');
              showRepairOption('complete.json version mismatch');
            }}
          }} catch (e) {{
            setProgress(0, 'Cache integrity sentinel is corrupt.');
            showRepairOption('invalid complete.json');
          }}
        }};
        xhr.onerror = function () {{
          setProgress(0, 'Could not verify complete.json sentinel.');
          showRepairOption('complete.json unreachable');
        }};
        xhr.send(null);
      }}

      retryBtn.onclick = function () {{
        retryBtn.style.display = 'none';
        verifySentinelThenInstall();
      }};

      addLog('[PSPackForge] ElNino version: ' + expectedVersion + ' (' + totalHint + ' web files)');
      var ac = window.applicationCache;
      if (!ac) {{
        setProgress(0, 'This browser does not expose window.applicationCache.');
        addLog('[PSPackForge] Open this URL from PS5 WebKit to cache offline.');
        openBtn.style.display = 'inline-block';
        return;
      }}

      ac.addEventListener('checking', function () {{
        setProgress(5, 'Checking offline cache manifest…');
        addLog('[AppCache] checking {manifest_href}');
      }}, false);

      ac.addEventListener('downloading', function () {{
        setProgress(10, 'Downloading ElNino files into PS5 WebKit cache…');
        addLog('[AppCache] downloading files…');
      }}, false);

      ac.addEventListener('progress', function (e) {{
        var loaded = (e && typeof e.loaded === 'number') ? e.loaded : 0;
        var total = (e && typeof e.total === 'number' && e.total > 0) ? e.total : totalHint;
        var pct = total > 0 ? (10 + (loaded / total) * 85) : 50;
        setProgress(pct, 'Caching file ' + loaded + ' / ' + total + '…');
      }}, false);

      ac.addEventListener('cached', function () {{
        addLog('[AppCache] cached successfully.');
        verifySentinelThenInstall();
      }}, false);

      ac.addEventListener('noupdate', function () {{
        addLog('[AppCache] cache already up to date.');
        verifySentinelThenInstall();
      }}, false);

      ac.addEventListener('updateready', function () {{
        try {{ ac.swapCache(); }} catch (ignore) {{}}
        addLog('[AppCache] updated cache ready.');
        verifySentinelThenInstall();
      }}, false);

      ac.addEventListener('error', function () {{
        setProgress(0, 'AppCache error — stale cache or interrupted transfer.');
        addLog('[AppCache] error while caching manifest.');
        showRepairOption('AppCache error event');
        retryBtn.style.display = 'inline-block';
      }}, false);
    }})();
  </script>
</body>
</html>
"#
    )
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn escape_js_single(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "")
}

/// Patches the fixed 256-byte `PSPF_ELNINO_HOST_URL=` configuration slot inside
/// `PSPackForge-ElNino-Installer.elf` in memory before streaming it to the PS5.
pub fn patch_installer_elf_host_url(elf_bytes: &mut [u8], base_url: &str) -> Result<(), String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(format!("Invalid installer host base URL: {trimmed}"));
    }
    let full = format!(
        "{}{trimmed}",
        std::str::from_utf8(ELNINO_INSTALLER_HOST_SENTINEL).unwrap_or("PSPF_ELNINO_HOST_URL=")
    );
    if full.len() >= ELNINO_INSTALLER_HOST_SLOT_LEN {
        return Err(format!(
            "Installer host URL is too long ({} bytes; max {})",
            full.len(),
            ELNINO_INSTALLER_HOST_SLOT_LEN - 1
        ));
    }

    let pos = elf_bytes
        .windows(ELNINO_INSTALLER_HOST_SENTINEL.len())
        .position(|w| w == ELNINO_INSTALLER_HOST_SENTINEL)
        .ok_or_else(|| {
            "PSPackForge-ElNino-Installer.elf is missing the PSPF_ELNINO_HOST_URL= config slot."
                .to_string()
        })?;
    if pos + ELNINO_INSTALLER_HOST_SLOT_LEN > elf_bytes.len() {
        return Err("PSPF_ELNINO_HOST_URL= slot extends past end of ELF binary.".to_string());
    }

    let slot = &mut elf_bytes[pos..pos + ELNINO_INSTALLER_HOST_SLOT_LEN];
    slot.fill(0);
    slot[..full.len()].copy_from_slice(full.as_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ps5_firmware_from_user_agent_and_enforces_range() {
        let ua_ok = "Mozilla/5.0 (PlayStation; PlayStation 5/14.23) AppleWebKit/605.1.15";
        let (code, label) = parse_ps5_fw_from_ua(ua_ok).unwrap();
        assert_eq!(code, 1423);
        assert_eq!(label, "14.23");
        assert!(is_ps5_fw_supported(code));
        assert!(is_ps5_fw_supported(1400));
        assert!(is_ps5_fw_supported(1442));

        let ua_old = "Mozilla/5.0 (PlayStation; PlayStation 5/10.01) AppleWebKit/605.1.15";
        let (old_code, old_label) = parse_ps5_fw_from_ua(ua_old).unwrap();
        assert_eq!(old_code, 1001);
        assert_eq!(old_label, "10.01");
        assert!(!is_ps5_fw_supported(old_code));
        assert!(!is_ps5_fw_supported(1450));

        assert!(parse_ps5_fw_from_ua("Mozilla/5.0 (Macintosh; Intel Mac OS X)").is_none());
    }

    #[test]
    fn sanitizes_paths_and_rejects_traversal() {
        assert_eq!(
            sanitize_relative_path("/src/firmware/offsets/14.23.js?v=123").as_deref(),
            Some("src/firmware/offsets/14.23.js")
        );
        assert!(sanitize_relative_path("../etc/passwd").is_none());
        assert!(sanitize_relative_path("src/../../secret").is_none());
        assert!(sanitize_relative_path(".git/config").is_none());
        assert!(sanitize_relative_path("a\\b.js").is_none());
    }

    #[test]
    fn transforms_index_html_for_offline_appcache_with_attribution() {
        let sample = r#"<!doctype html>
<html lang="en">
  <head>
    <meta http-equiv="Cache-Control" content="no-cache, no-store, must-revalidate" />
  </head>
  <body>
    <main>
      <p>by BreadJS</p>
    </main>
    <script>
      const FALLBACK = 'https://breadjs.github.io/elnino/src/main.js';
      const cacheBust = '?v=' + Date.now();
      load('src/main.js', function () {
          load(FALLBACK);
        });
    </script>
  </body>
</html>"#;

        let out = transform_elnino_index_html(sample, Some("/cache.appcache"), true);
        assert!(out.contains("<html lang=\"en\" manifest=\"/cache.appcache\">"));
        assert!(!out.contains("no-store"));
        assert!(out.contains("const cacheBust = '';"));
        assert!(!out.contains("breadjs.github.io"));
        assert!(out.contains("BreadJS"));
        assert!(out.contains("PSPackForge"));
        assert!(out.contains("GPL-3.0"));
        assert!(out.contains("../app/index.html"));
    }

    #[test]
    fn transforms_main_js_for_static_cache_keys_and_local_payloads() {
        let sample = r#"
const CACHE_TAG = String(Date.now());
script.src = src.includes('?') ? src : `${src}?v=${CACHE_TAG}`;
const pmUrl = 'https://raw.githubusercontent.com/BreadJS/elnino/main/payloads/pldmgr_v0.6.6.elf';
"#;
        let out = transform_elnino_main_js(sample, Some(ELNINO_LOCAL_PAYLOADS_DIR));
        assert!(out.contains("const CACHE_TAG = 'offline';"));
        assert!(out.contains("script.src = src.split('?')[0];"));
        assert!(out.contains(
            "const pmUrl = 'file:/data/pspackforge_elnino/payloads/pldmgr_v0.6.6.elf';"
        ));
    }

    #[test]
    fn builds_manifest_with_pointer_elnino_tree_and_trailing_complete_sentinel() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("index.html"), b"<html>ok</html>").unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        fs::write(tmp.path().join("src/main.js"), b"console.log(1)").unwrap();
        fs::create_dir_all(tmp.path().join("payloads")).unwrap();
        fs::write(tmp.path().join("payloads/pldmgr_v0.6.6.elf"), b"\x7fELF").unwrap();

        let bundle = build_offline_bundle_manifest(tmp.path(), "abc1234").unwrap();
        assert_eq!(bundle.title_id, "PSPF00014");
        assert_eq!(bundle.loopback_port, 17773);
        assert_eq!(bundle.files.len(), 3);
        assert_eq!(
            detect_payload_manager_filename(&bundle.files).as_deref(),
            Some("pldmgr_v0.6.6.elf")
        );

        let manifest = build_appcache_manifest(&bundle.files, "abc1234", "");
        assert!(manifest.starts_with("CACHE MANIFEST\n"));
        assert!(manifest.contains("https://github.com/BreadJS/elnino (GPL-3.0)"));
        assert!(manifest.contains("/index.html\n"));
        assert!(manifest.contains("/app/index.html\n"));
        assert!(manifest.contains("/elnino/index.html\n"));
        assert!(manifest.contains("/elnino/src/main.js\n"));
        assert!(!manifest.contains("pldmgr_v0.6.6.elf"));
        // Integrity sentinel must immediately precede NETWORK: section (i.e. last in CACHE:)
        assert!(manifest.contains("/app/complete.json\n\nNETWORK:\n*\n"));
    }

    #[test]
    fn renders_pointer_and_firmware_gated_installer_pages() {
        let pointer = render_pointer_landing_html(
            "abc1234",
            12,
            "/cache.appcache",
            "../elnino/index.html",
            Some("file:/data/pspackforge_elnino/payloads/pldmgr_v0.6.6.elf"),
        );
        assert!(pointer.contains("manifest=\"/cache.appcache\""));
        assert!(pointer.contains("Run ElNino Jailbreak"));
        assert!(pointer.contains("Launch Payload Manager Only"));
        assert!(pointer.contains("complete.json"));
        assert!(pointer.contains("BreadJS"));

        let blocked = render_installer_progress_html(
            "abc1234",
            12,
            "/cache.appcache",
            "/app/index.html",
            "/app/complete.json",
            true,
            Some("10.01"),
        );
        assert!(!blocked.contains("manifest=\"/cache.appcache\""));
        assert!(blocked.contains("'10.01'"));
        assert!(blocked.contains("POST', '/repair'"));

        let allowed = render_installer_progress_html(
            "abc1234",
            12,
            "/cache.appcache",
            "/app/index.html",
            "/app/complete.json",
            true,
            None,
        );
        assert!(allowed.contains("manifest=\"/cache.appcache\""));
        assert!(allowed.contains("verifySentinelThenInstall"));
    }

    #[test]
    fn patches_installer_elf_host_url_slot_safely() {
        let mut fake_elf = vec![0u8; 512];
        fake_elf[0..4].copy_from_slice(b"\x7fELF");
        let sentinel = b"PSPF_ELNINO_HOST_URL=http://127.0.0.1:80/pspf-offline";
        fake_elf[128..128 + sentinel.len()].copy_from_slice(sentinel);

        patch_installer_elf_host_url(&mut fake_elf, "http://192.168.1.42:8080/pspf-offline")
            .unwrap();
        let patched_str = std::str::from_utf8(
            &fake_elf[128..128 + "PSPF_ELNINO_HOST_URL=http://192.168.1.42:8080/pspf-offline".len()],
        )
        .unwrap();
        assert_eq!(
            patched_str,
            "PSPF_ELNINO_HOST_URL=http://192.168.1.42:8080/pspf-offline"
        );
        assert_eq!(
            fake_elf[128 + "PSPF_ELNINO_HOST_URL=http://192.168.1.42:8080/pspf-offline".len()],
            0
        );
    }

    #[test]
    fn embedded_tile_icon_is_valid_png() {
        assert!(ELNINO_TILE_ICON_PNG.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(ELNINO_TILE_ICON_PNG.len() > 1024);
        assert!(ELNINO_TILE_ICON_SVG.contains("<svg"));
        assert!(ELNINO_TILE_ICON_SVG.contains("BreadJS"));
    }
}
