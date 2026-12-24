// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::path::Path;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use crate::APP_USER_AGENT;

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

/// Uploads and optionally launches an ELF via PS5 Payload Manager (`pldmgr :8084`).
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
    let client = reqwest::Client::builder()
        .user_agent(APP_USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let upload_url = format!(
        "http://{}:{port}/api/payloads/upload?filename={filename}&install=1",
        host.trim()
    );
    client
        .post(&upload_url)
        .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
        .body(bytes)
        .send()
        .await
        .map_err(|e| format!("Failed uploading {filename} to Payload Manager: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Payload Manager rejected upload of {filename}: {e}"))?;

    let launch_url = format!("http://{}:{port}/api/payloads/launch", host.trim());
    let _ = client
        .post(&launch_url)
        .json(&serde_json::json!({ "name": filename }))
        .send()
        .await;

    Ok(format!(
        "Installed & launched {filename} via Payload Manager at {}:{port}",
        host.trim()
    ))
}

/// Ensures `bind6=::` is present in `nanodns.ini` for IPv6 Sony update leak protection.
pub fn patch_nanodns_ini_bind6(existing: &str) -> String {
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
        lines.push("bind6=::".to_string());
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_nanodns_ini_bind6_idempotently() {
        assert_eq!(patch_nanodns_ini_bind6(""), "bind6=::\n");
        assert_eq!(
            patch_nanodns_ini_bind6("bind=0.0.0.0\nbind6=::1\n"),
            "bind=0.0.0.0\nbind6=::\n"
        );
    }
}
