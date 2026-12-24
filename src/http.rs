// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio_rustls::rustls::ServerConfig;

use crate::SERVER_HEADER;

const MAX_HEADER_BYTES: usize = 32 * 1024;
const MAX_POST_BODY_BYTES: usize = 64 * 1024 * 1024;

pub struct ParsedHttpRequest {
    pub method: String,
    pub raw_path: String,
    pub user_agent: Option<String>,
}

pub async fn read_http_request<S>(stream: &mut S) -> std::io::Result<Option<ParsedHttpRequest>>
where
    S: AsyncReadExt + Unpin,
{
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        if buf.len() >= MAX_HEADER_BYTES {
            return Ok(None);
        }
        let n = stream.read(&mut tmp).await?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
    };

    let header_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_str.split("\r\n");
    let first_line = lines.next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let raw_path = parts.next().unwrap_or("/").to_string();

    let mut content_length: usize = 0;
    let mut user_agent: Option<String> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            if key.eq_ignore_ascii_case("Content-Length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0).min(MAX_POST_BODY_BYTES);
            } else if key.eq_ignore_ascii_case("User-Agent") {
                let ua = v.trim();
                if !ua.is_empty() {
                    user_agent = Some(ua.to_string());
                }
            }
        }
    }

    let body_start = header_end + 4;
    let body_len = buf.len().saturating_sub(body_start);
    if body_len < content_length {
        let remaining = content_length - body_len;
        let mut extra = vec![0u8; remaining];
        stream.read_exact(&mut extra).await?;
    }

    Ok(Some(ParsedHttpRequest {
        method,
        raw_path,
        user_agent,
    }))
}

pub fn resolve_safe_www_path(root: &Path, raw_path: &str) -> Option<PathBuf> {
    let clean = raw_path.split('?').next().unwrap_or("/");
    let trimmed = clean.trim_start_matches('/');
    let segments: Vec<&str> = Path::new(trimmed)
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => s.to_str(),
            _ => None,
        })
        .collect();

    let doc_root = root.join("document/en/ps5");
    let search_roots: Vec<PathBuf> = if doc_root.is_dir() {
        vec![root.to_path_buf(), doc_root]
    } else {
        vec![root.to_path_buf()]
    };

    for base in &search_roots {
        for start in 0..segments.len() {
            let mut candidate = base.clone();
            for seg in &segments[start..] {
                candidate.push(seg);
            }
            if candidate.is_dir() {
                candidate.push("index.html");
            }
            if candidate.exists() && candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    let is_html_or_root = segments.is_empty()
        || trimmed == "index"
        || trimmed.ends_with('/')
        || trimmed.ends_with(".html")
        || trimmed.ends_with(".htm");
    if is_html_or_root {
        for base in &search_roots {
            let idx = base.join("index.html");
            if idx.exists() && idx.is_file() {
                return Some(idx);
            }
        }
    }
    None
}

pub fn mime_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("manifest") | Some("appcache") => "text/cache-manifest; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("wasm") => "application/wasm",
        Some("elf") | Some("bin") => "application/octet-stream",
        _ => "application/octet-stream",
    }
}

pub fn build_self_signed_tls_config(lan_ip: &str) -> Result<Arc<ServerConfig>, String> {
    let mut params = rcgen::CertificateParams::new(vec![
        "manuals.playstation.net".to_string(),
        "www.playstation.net".to_string(),
        "localhost".to_string(),
        lan_ip.to_string(),
        "127.0.0.1".to_string(),
    ])
    .map_err(|e| format!("TLS cert params error: {e}"))?;
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, "manuals.playstation.net");
    let key_pair =
        rcgen::KeyPair::generate().map_err(|e| format!("TLS key generation failed: {e}"))?;
    let cert = params
        .self_signed(&key_pair)
        .map_err(|e| format!("TLS self-signed cert failed: {e}"))?;

    let cert_der = CertificateDer::from(cert.der().to_vec());
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));

    // `ring` avoids CMake/Perl/Go native toolchain dependencies (unlike `aws-lc-sys`)
    // and is more than sufficient for local LAN self-signed TLS serving PlayStation User's Guide.
    #[allow(deprecated)]
    let provider = Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("Rustls protocol config error: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key_der)
        .map_err(|e| format!("Rustls server config error: {e}"))?;

    Ok(Arc::new(config))
}

pub async fn write_http_response<S>(
    stream: &mut S,
    status_line: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()>
where
    S: AsyncWriteExt + Unpin,
{
    write_http_response_with_cache(stream, status_line, content_type, body, head_only, false).await
}

pub async fn write_http_response_with_cache<S>(
    stream: &mut S,
    status_line: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
    allow_appcache: bool,
) -> std::io::Result<()>
where
    S: AsyncWriteExt + Unpin,
{
    let cache_headers = if content_type == "text/cache-manifest; charset=utf-8" {
        "Cache-Control: no-cache, must-revalidate"
    } else if allow_appcache {
        "Cache-Control: public, max-age=3600"
    } else {
        "Cache-Control: no-store, no-cache, must-revalidate, max-age=0\r\nPragma: no-cache\r\nExpires: 0"
    };
    let header = format!(
        "{status_line}\r\nServer: {SERVER_HEADER}\r\nX-Powered-By: PSPackForge (https://pspackforge.com)\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{cache_headers}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes()).await?;
    if !head_only {
        stream.write_all(body).await?;
    }
    stream.flush().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn builds_self_signed_tls_config() {
        let cfg = build_self_signed_tls_config("192.168.1.50");
        assert!(cfg.is_ok(), "TLS config failed: {:?}", cfg.err());
    }

    #[test]
    fn resolves_guide_assets_safely_and_blocks_traversal() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("index.html"), b"<html>ok</html>").unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        fs::write(tmp.path().join("src/boot.js"), b"console.log(1)").unwrap();

        assert_eq!(
            resolve_safe_www_path(tmp.path(), "/document/en/ps5/src/boot.js").unwrap(),
            tmp.path().join("src/boot.js")
        );
        assert!(resolve_safe_www_path(tmp.path(), "/document/en/ps5/missing.js").is_none());
        assert_eq!(
            resolve_safe_www_path(tmp.path(), "/../../index.html").unwrap(),
            tmp.path().join("index.html")
        );
    }
}
