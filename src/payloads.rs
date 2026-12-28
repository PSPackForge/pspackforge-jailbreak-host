// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use crate::APP_USER_AGENT;

fn base_url(host: &str, port: u16) -> Result<String, String> {
    let clean = host.trim();
    if clean.is_empty() {
        return Err("Console IP address is not configured.".to_string());
    }
    let port = if port == 0 { 8084 } else { port };
    Ok(format!("http://{clean}:{port}"))
}

fn build_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(APP_USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

fn url_encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn url_encode_path_preserving_slash(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Sends a raw `.elf` or `.bin` payload over TCP (compatible with `elfldr :9021`
/// on PS5 and GoldHEN `BinLoader :9090` / `:9020` on PS4).
pub async fn send_raw_elf(host: &str, port: u16, file_path: &Path) -> Result<usize, String> {
    let bytes = tokio::fs::read(file_path)
        .await
        .map_err(|e| format!("Failed reading {}: {e}", file_path.display()))?;
    send_raw_elf_bytes(host, port, &bytes).await
}

/// Sends an in-memory `.elf` or `.bin` payload slice over TCP.
pub async fn send_raw_elf_bytes(host: &str, port: u16, bytes: &[u8]) -> Result<usize, String> {
    if bytes.is_empty() {
        return Err("Payload buffer is empty.".to_string());
    }
    let addr = format!("{}:{port}", host.trim());
    let mut stream = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect(&addr))
        .await
        .map_err(|_| format!("Connection timed out to {addr}"))?
        .map_err(|e| format!("Failed connecting to {addr}: {e}"))?;

    stream
        .write_all(bytes)
        .await
        .map_err(|e| format!("Failed sending payload to {addr}: {e}"))?;
    stream
        .shutdown()
        .await
        .map_err(|e| format!("Failed closing payload stream to {addr}: {e}"))?;
    Ok(bytes.len())
}

/// Returns `true` when PS5 Payload Manager HTTP API (`:8084`) responds to `/version`.
pub async fn is_payload_manager_ready(host: &str, port: u16) -> bool {
    let Ok(base) = base_url(host, port) else {
        return false;
    };
    let Ok(client) = build_client(2) else {
        return false;
    };
    client
        .get(format!("{base}/version"))
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false)
}

/// Uploads an ELF buffer via Payload Manager `v0.6.6` (`POST /manage:upload?filename=...&mode=new|replace`).
pub async fn upload_payload_bytes(
    host: &str,
    port: u16,
    filename: &str,
    bytes: Vec<u8>,
    overwrite: bool,
) -> Result<String, String> {
    let base = base_url(host, port)?;
    let client = build_client(30)?;
    let encoded_name = url_encode_component(filename.trim());

    let modes: &[&str] = if overwrite {
        &["new", "replace"]
    } else {
        &["new"]
    };

    let mut last_err = String::new();
    for &mode in modes {
        let url = format!("{base}/manage:upload?filename={encoded_name}&mode={mode}");
        let resp = client
            .post(&url)
            .header(reqwest::header::ORIGIN, &base)
            .header(reqwest::header::REFERER, format!("{base}/"))
            .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
            .body(bytes.clone())
            .send()
            .await
            .map_err(|e| format!("Failed uploading {filename} to Payload Manager: {e}"))?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if status.is_success() {
            return Ok(filename.to_string());
        }
        last_err = format!("HTTP {status}: {}", text.trim());
        if status.as_u16() == 409 && overwrite {
            continue;
        }
    }
    Err(format!(
        "Payload Manager rejected upload of {filename} ({last_err})"
    ))
}

/// Launches a saved payload via Payload Manager `v0.6.6` (`POST /loadpayload:<target>`).
pub async fn launch_payload(host: &str, port: u16, target: &str) -> Result<String, String> {
    let base = base_url(host, port)?;
    let client = build_client(15)?;
    let encoded = url_encode_path_preserving_slash(target.trim());
    let resp = client
        .post(format!("{base}/loadpayload:{encoded}"))
        .header(reqwest::header::ORIGIN, &base)
        .header(reqwest::header::REFERER, format!("{base}/"))
        .send()
        .await
        .map_err(|e| format!("Failed launching {target}: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Launch {target} failed (HTTP {status}): {}", text.trim()));
    }
    Ok(text)
}

/// Deletes a saved payload from Payload Manager (`POST /manage:delete?filename=...`).
pub async fn delete_payload(host: &str, port: u16, target: &str) -> Result<String, String> {
    let base = base_url(host, port)?;
    let client = build_client(12)?;
    let encoded = url_encode_component(target.trim());
    let resp = client
        .post(format!("{base}/manage:delete?filename={encoded}"))
        .header(reqwest::header::ORIGIN, &base)
        .header(reqwest::header::REFERER, format!("{base}/"))
        .send()
        .await
        .map_err(|e| format!("Failed deleting {target}: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Delete {target} failed (HTTP {status}): {}", text.trim()));
    }
    Ok(text)
}

/// Uploads and launches an ELF file via PS5 Payload Manager (`pldmgr :8084`).
pub async fn upload_and_launch_payload_manager(
    host: &str,
    port: u16,
    file_path: &Path,
) -> Result<String, String> {
    let filename = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid payload filename".to_string())?
        .to_string();
    let bytes = tokio::fs::read(file_path)
        .await
        .map_err(|e| format!("Failed reading {}: {e}", file_path.display()))?;
    upload_and_launch_payload_manager_bytes(host, port, &filename, bytes).await
}

/// Uploads and launches an in-memory ELF buffer via PS5 Payload Manager.
pub async fn upload_and_launch_payload_manager_bytes(
    host: &str,
    port: u16,
    filename: &str,
    bytes: Vec<u8>,
) -> Result<String, String> {
    let saved = upload_payload_bytes(host, port, filename, bytes, true).await?;
    let _ = launch_payload(host, port, &saved).await;
    Ok(format!(
        "Installed & launched {saved} via Payload Manager at {}:{port}",
        host.trim()
    ))
}

/// Adds a repository source JSON URL to Payload Manager (`GET /sources_list` + `POST /sources_set`)
/// and enables `MULTI_SOURCES_ENABLED`. Returns `Ok(true)` if newly added, `Ok(false)` if already present.
pub async fn add_repository_source(
    host: &str,
    port: u16,
    id: &str,
    name: &str,
    url: &str,
) -> Result<bool, String> {
    let base = base_url(host, port)?;
    let client = build_client(12)?;

    let list_val: serde_json::Value = client
        .get(format!("{base}/sources_list"))
        .send()
        .await
        .map_err(|e| format!("Failed fetching /sources_list: {e}"))?
        .json()
        .await
        .unwrap_or_else(|_| serde_json::json!([]));

    let mut sources = list_val
        .get("sources")
        .and_then(|v| v.as_array())
        .or_else(|| list_val.as_array())
        .cloned()
        .unwrap_or_default();

    // Automatically remove the legacy Enyutech Curated Payloads repository if present
    // so it never conflicts with the official PSPackForge Payloads Mirror.
    let before_len = sources.len();
    sources.retain(|item| {
        let u = item
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let n = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_legacy_enyutech =
            u.contains("enyutech.github.io/ps5-payload-repo") || n.contains("enyutech curated payloads");
        !is_legacy_enyutech
    });
    let removed_legacy = sources.len() != before_len;

    let already = sources.iter().any(|s| {
        s.get("url")
            .and_then(|v| v.as_str())
            .map(|u| u.eq_ignore_ascii_case(url))
            .unwrap_or(false)
    });

    if !already {
        sources.push(serde_json::json!({
            "id": id,
            "name": name,
            "url": url,
            "removable": true,
        }));
    }

    if !already || removed_legacy {
        let body = serde_json::json!({ "sources": sources }).to_string();
        let resp = client
            .post(format!("{base}/sources_set"))
            .header("X-PLDMGR-Request", "1")
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .await
            .map_err(|e| format!("Failed posting /sources_set: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("POST /sources_set failed: HTTP {}", resp.status()));
        }
    }

    let cfg_body = serde_json::json!({ "MULTI_SOURCES_ENABLED": true }).to_string();
    let _ = client
        .post(format!("{base}/set_config"))
        .header("X-PLDMGR-Request", "1")
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(cfg_body)
        .send()
        .await;

    // Refresh Payload Manager's cached repository catalogs so newly added payloads
    // are immediately visible to /repository_install even if the source existed earlier.
    if let Ok(refresh_client) = build_client(20) {
        let _ = refresh_client
            .post(format!("{base}/repository_refresh"))
            .header("X-PLDMGR-Request", "1")
            .send()
            .await;
    }

    Ok(!already)
}

/// Installs a payload directly from a registered repository source (`POST /repository_install`),
/// handling 409 / `{"ok":false,"conflict":{"slot":...}}` responses with `mode=replace`.
pub async fn install_from_repository(
    host: &str,
    port: u16,
    repo_id: &str,
    source_url: &str,
) -> Result<Option<String>, String> {
    let base = base_url(host, port)?;
    let client = build_client(45)?;
    let enc_id = url_encode_component(repo_id);
    let enc_src = url_encode_component(source_url);

    let first_url = format!("{base}/repository_install?id={enc_id}&source_url={enc_src}");
    let resp = client
        .post(&first_url)
        .header("X-PLDMGR-Request", "1")
        .send()
        .await
        .map_err(|e| format!("repository_install({repo_id}) failed: {e}"))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    let parsed = serde_json::from_str::<serde_json::Value>(&text).ok();

    let is_ok = status.is_success()
        && parsed
            .as_ref()
            .and_then(|v| v.get("ok").and_then(|b| b.as_bool()))
            .unwrap_or(true);
    if is_ok {
        let fname = parsed
            .as_ref()
            .and_then(|v| {
                v.get("filename")
                    .or_else(|| v.get("file"))
                    .or_else(|| v.get("path"))
                    .or_else(|| v.get("name"))
            })
            .and_then(|v| v.as_str())
            .map(|s| s.rsplit('/').next().unwrap_or(s).to_string());
        return Ok(fname);
    }

    let is_conflict = status.as_u16() == 409
        || parsed
            .as_ref()
            .and_then(|v| v.get("conflict"))
            .is_some_and(|c| c.as_bool() == Some(true) || c.is_object());
    if is_conflict {
        let replace_slot = parsed
            .as_ref()
            .and_then(|v| {
                v.get("conflict")
                    .and_then(|c| c.get("slot").or(Some(c)))
                    .or_else(|| v.get("existing").and_then(|e| e.get("slot")))
                    .or_else(|| v.get("conflict_slot").and_then(|e| e.get("slot")))
                    .or_else(|| v.get("slot"))
                    .and_then(|x| x.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
            });
        let retry_url = if let Some(slot) = replace_slot {
            format!(
                "{base}/repository_install?id={enc_id}&source_url={enc_src}&mode=replace&replace_slot={}",
                url_encode_component(&slot)
            )
        } else {
            format!("{base}/repository_install?id={enc_id}&source_url={enc_src}&mode=replace")
        };
        let resp2 = client
            .post(&retry_url)
            .header("X-PLDMGR-Request", "1")
            .send()
            .await
            .map_err(|e| format!("repository_install replace({repo_id}) failed: {e}"))?;
        let status2 = resp2.status();
        let text2 = resp2.text().await.unwrap_or_default();
        let parsed2 = serde_json::from_str::<serde_json::Value>(&text2).ok();
        let retry_ok = status2.is_success()
            && parsed2
                .as_ref()
                .and_then(|v| v.get("ok").and_then(|b| b.as_bool()))
                .unwrap_or(true);
        if retry_ok {
            let fname = parsed2
                .as_ref()
                .and_then(|v| {
                    v.get("filename")
                        .or_else(|| v.get("file"))
                        .or_else(|| v.get("path"))
                        .or_else(|| v.get("name"))
                })
                .and_then(|v| v.as_str())
                .map(|s| s.rsplit('/').next().unwrap_or(s).to_string());
            return Ok(fname);
        }
        return Err(format!("HTTP {status2}: {}", text2.trim()));
    }

    Err(format!("HTTP {status}: {}", text.trim()))
}

#[derive(Debug, Clone)]
pub struct SavedPayloadEntry {
    pub path: String,
    pub filename: String,
}

/// Fetches running process names (lowercased) and saved payload entries from Payload Manager.
pub async fn fetch_processes_and_saved(
    host: &str,
    port: u16,
) -> (Vec<String>, Vec<SavedPayloadEntry>) {
    let Ok(base) = base_url(host, port) else {
        return (Vec::new(), Vec::new());
    };
    let Ok(client) = build_client(6) else {
        return (Vec::new(), Vec::new());
    };

    let procs = match client.get(format!("{base}/processes_list")).send().await {
        Ok(resp) => match resp.json::<serde_json::Value>().await {
            Ok(v) => v
                .get("processes")
                .and_then(|p| p.as_array())
                .or_else(|| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|p| {
                            p.get("name")
                                .and_then(|n| n.as_str())
                                .map(|s| s.to_ascii_lowercase())
                        })
                        .collect()
                })
                .unwrap_or_default(),
            Err(_) => Vec::new(),
        },
        Err(_) => Vec::new(),
    };

    let saved = match client.get(format!("{base}/list_payloads")).send().await {
        Ok(resp) => match resp.json::<serde_json::Value>().await {
            Ok(v) => v
                .get("payloads")
                .and_then(|p| p.as_array())
                .or_else(|| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|item| {
                            let path = item
                                .get("path")
                                .or_else(|| item.get("filename"))
                                .and_then(|x| x.as_str())?
                                .to_string();
                            let filename = item
                                .get("filename")
                                .and_then(|x| x.as_str())
                                .map(ToString::to_string)
                                .unwrap_or_else(|| {
                                    path.rsplit('/').next().unwrap_or(&path).to_string()
                                });
                            Some(SavedPayloadEntry { path, filename })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            Err(_) => Vec::new(),
        },
        Err(_) => Vec::new(),
    };

    (procs, saved)
}

/// Enables `AUTOLOAD_ENABLED` and writes `AUTOLOAD_LIST` on Payload Manager (`POST /set_config`).
pub async fn set_autoload_config(
    host: &str,
    port: u16,
    autoload_list: &[String],
) -> Result<(), String> {
    let base = base_url(host, port)?;
    let client = build_client(10)?;
    let body = serde_json::json!({
        "AUTOLOAD_ENABLED": true,
        "AUTOLOAD_LIST": autoload_list,
    })
    .to_string();
    let resp = client
        .post(format!("{base}/set_config"))
        .header(reqwest::header::ORIGIN, &base)
        .header(reqwest::header::REFERER, format!("{base}/"))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await
        .map_err(|e| format!("Failed updating AUTOLOAD_LIST: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("POST /set_config failed: HTTP {}", resp.status()));
    }
    Ok(())
}

/// Checks whether `PSPackForge-Helper` (`:7773`) responds `ok: true` on `/health`.
pub async fn is_helper_health_ready(host: &str, port: u16) -> bool {
    let clean = host.trim();
    if clean.is_empty() {
        return false;
    }
    let Ok(client) = build_client(2) else {
        return false;
    };
    let port = if port == 0 { 7773 } else { port };
    match client.get(format!("http://{clean}:{port}/health")).send().await {
        Ok(r) if r.status().is_success() => r
            .json::<serde_json::Value>()
            .await
            .ok()
            .and_then(|v| v.get("ok").and_then(|b| b.as_bool()))
            .unwrap_or(false),
        _ => false,
    }
}

/// Requests a clean PS5 reboot via `PSPackForge-Helper` (`POST /power`).
pub async fn reboot_ps5_via_helper(host: &str, port: u16) -> Result<String, String> {
    let clean = host.trim();
    if clean.is_empty() {
        return Err("PS5 IP address is not set.".to_string());
    }
    let client = build_client(5)?;
    let port = if port == 0 { 7773 } else { port };
    let resp = client
        .post(format!("http://{clean}:{port}/power"))
        .json(&serde_json::json!({ "action": "reboot" }))
        .send()
        .await
        .map_err(|e| format!("Failed sending reboot command to PSPackForge Helper: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Helper /power failed: HTTP {}", resp.status()));
    }
    Ok(format!("Sent reboot command to PS5 at {clean}:{port}."))
}

const DEFAULT_NANODNS_INI: &str = "\
[general]
log=/data/nanodns/nanodns.log
debug=0
quiet=0
bind=127.0.0.1
bind6=::

[upstream]
server=1.1.1.1
server=8.8.8.8
server=77.88.8.8
timeout_ms=1500

[overrides]
*.playstation.com=0.0.0.0
*.playstation.com.*=0.0.0.0
playstation.com=0.0.0.0
*.playstation.net=0.0.0.0
*.playstation.net.*=0.0.0.0
*.psndl.net=0.0.0.0
playstation.net=0.0.0.0
psndl.net=0.0.0.0

[exceptions]
feature.api.playstation.com
*.stun.playstation.net
stun.*.playstation.net
ena.net.playstation.net
post.net.playstation.net
gst.prod.dl.playstation.net
";

/// Ensures `bind6=::` and full default Sony `[overrides]` are present in `nanodns.ini`
/// so nanoDNS never boots with 0 block rules when pre-created on a fresh console.
pub fn patch_nanodns_ini_bind6(existing: &str) -> String {
    let has_overrides = existing
        .lines()
        .any(|l| l.trim().eq_ignore_ascii_case("[overrides]"));
    if existing.trim().is_empty() || !has_overrides {
        return DEFAULT_NANODNS_INI.to_string();
    }

    let mut lines: Vec<String> = Vec::new();
    let mut replaced = false;
    for raw_line in existing.lines() {
        let trimmed = raw_line.trim();
        let is_bind6 = trimmed
            .split_once('=')
            .map(|(k, _)| k.trim().eq_ignore_ascii_case("bind6"))
            .unwrap_or(false);
        if is_bind6 {
            if !replaced {
                lines.push("bind6=::".to_string());
                replaced = true;
            }
        } else {
            lines.push(raw_line.to_string());
        }
    }
    if !replaced {
        if let Some(pos) = lines
            .iter()
            .position(|l| l.trim().eq_ignore_ascii_case("[general]"))
        {
            lines.insert(pos + 1, "bind6=::".to_string());
        } else {
            lines.insert(0, "bind6=::".to_string());
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

async fn ftp_read_reply(reader: &mut BufReader<tokio::net::tcp::OwnedReadHalf>) -> Result<(u16, String), String> {
    let mut full = String::new();
    let code;
    loop {
        let mut line = String::new();
        let n = tokio::time::timeout(Duration::from_secs(5), reader.read_line(&mut line))
            .await
            .map_err(|_| "FTP reply timeout".to_string())?
            .map_err(|e| format!("FTP read error: {e}"))?;
        if n == 0 {
            return Err("FTP server closed connection".to_string());
        }
        full.push_str(&line);
        let bytes = line.as_bytes();
        if bytes.len() >= 4 && bytes[0..3].iter().all(|b| b.is_ascii_digit()) {
            let parsed = line[0..3].parse::<u16>().unwrap_or(0);
            if bytes[3] == b' ' {
                code = parsed;
                break;
            }
        }
    }
    Ok((code, full))
}

fn parse_pasv_port(reply: &str) -> Option<u16> {
    let start = reply.find('(')?;
    let end = reply[start + 1..].find(')')?;
    let parts: Vec<u16> = reply[start + 1..start + 1 + end]
        .split(',')
        .filter_map(|s| s.trim().parse::<u16>().ok())
        .collect();
    if parts.len() != 6 {
        return None;
    }
    Some(parts[4] * 256 + parts[5])
}

/// Minimal pure-Tokio passive FTP helper to pre-write `/data/nanodns/nanodns.ini` (`bind6=::`).
pub async fn write_nanodns_ini_over_ftp(host: &str, ftp_port: u16) -> Result<(), String> {
    let clean = host.trim();
    let addr = format!("{clean}:{ftp_port}");
    let stream = tokio::time::timeout(Duration::from_secs(5), TcpStream::connect(&addr))
        .await
        .map_err(|_| format!("FTP connect timeout ({addr})"))?
        .map_err(|e| format!("FTP connect failed ({addr}): {e}"))?;
    let (rh, mut wh) = stream.into_split();
    let mut reader = BufReader::new(rh);

    let _ = ftp_read_reply(&mut reader).await?;
    for cmd in [
        "USER anonymous\r\n",
        "PASS anonymous\r\n",
        "TYPE I\r\n",
        "MKD /data/nanodns\r\n",
    ] {
        wh.write_all(cmd.as_bytes())
            .await
            .map_err(|e| format!("FTP write error: {e}"))?;
        let _ = ftp_read_reply(&mut reader).await?;
    }

    // Read existing nanodns.ini if present
    let mut existing = String::new();
    wh.write_all(b"PASV\r\n")
        .await
        .map_err(|e| format!("FTP PASV error: {e}"))?;
    if let Ok((227, pasv_reply)) = ftp_read_reply(&mut reader).await {
        if let Some(data_port) = parse_pasv_port(&pasv_reply) {
            if let Ok(Ok(mut data_sock)) = tokio::time::timeout(
                Duration::from_secs(4),
                TcpStream::connect(format!("{clean}:{data_port}")),
            )
            .await
            {
                let _ = wh.write_all(b"RETR /data/nanodns/nanodns.ini\r\n").await;
                if let Ok((code, _)) = ftp_read_reply(&mut reader).await {
                    if code == 150 || code == 125 {
                        let mut buf = Vec::new();
                        let _ = tokio::time::timeout(
                            Duration::from_secs(4),
                            data_sock.read_to_end(&mut buf),
                        )
                        .await;
                        existing = String::from_utf8_lossy(&buf).to_string();
                        let _ = ftp_read_reply(&mut reader).await;
                    }
                }
            }
        }
    }

    let patched = patch_nanodns_ini_bind6(&existing);

    wh.write_all(b"PASV\r\n")
        .await
        .map_err(|e| format!("FTP PASV error: {e}"))?;
    let (pasv_code, pasv_reply) = ftp_read_reply(&mut reader).await?;
    if pasv_code != 227 {
        return Err(format!("FTP PASV rejected (code {pasv_code})"));
    }
    let data_port = parse_pasv_port(&pasv_reply)
        .ok_or_else(|| format!("Invalid FTP PASV reply: {pasv_reply}"))?;

    let mut data_sock = tokio::time::timeout(
        Duration::from_secs(5),
        TcpStream::connect(format!("{clean}:{data_port}")),
    )
    .await
    .map_err(|_| "FTP data connect timeout".to_string())?
    .map_err(|e| format!("FTP data connect failed: {e}"))?;

    wh.write_all(b"STOR /data/nanodns/nanodns.ini\r\n")
        .await
        .map_err(|e| format!("FTP STOR write error: {e}"))?;
    let (stor_code, stor_reply) = ftp_read_reply(&mut reader).await?;
    if stor_code != 150 && stor_code != 125 {
        return Err(format!(
            "FTP STOR /data/nanodns/nanodns.ini rejected ({stor_code}: {})",
            stor_reply.trim()
        ));
    }

    data_sock
        .write_all(patched.as_bytes())
        .await
        .map_err(|e| format!("FTP data upload failed: {e}"))?;
    let _ = data_sock.shutdown().await;
    drop(data_sock);

    let (done_code, _) = ftp_read_reply(&mut reader).await?;
    let _ = wh.write_all(b"QUIT\r\n").await;
    if done_code >= 400 {
        return Err(format!("FTP STOR completion failed (code {done_code})"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_nanodns_ini_bind6_idempotently() {
        for input in ["", "bind6=::\n", "bind6=::1\n"] {
            let out = patch_nanodns_ini_bind6(input);
            assert!(out.contains("bind6=::\n"));
            assert!(out.contains("[overrides]\n"));
            assert!(out.contains("*.playstation.net=0.0.0.0\n"));
            assert!(out.contains("*.playstation.com=0.0.0.0\n"));
        }
        assert_eq!(
            patch_nanodns_ini_bind6("[general]\nbind=127.0.0.1\nbind6=::1\n\n[overrides]\n*.playstation.net=0.0.0.0\n"),
            "[general]\nbind=127.0.0.1\nbind6=::\n\n[overrides]\n*.playstation.net=0.0.0.0\n"
        );
    }

    #[test]
    fn parses_ftp_pasv_port() {
        assert_eq!(
            parse_pasv_port("227 Entering Passive Mode (192,168,0,144,195,80)."),
            Some(195 * 256 + 80)
        );
    }
}
