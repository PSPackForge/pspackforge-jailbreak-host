// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::collections::VecDeque;
use std::fs;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::{watch, Mutex, Notify, RwLock};
use tokio_rustls::TlsAcceptor;

use crate::assets::{
    extract_elnino_zipball_assets, extract_embedded_zip_from_host_script,
    extract_webkitty_zipball_assets,
};
use crate::config::{HostConfig, HostMode};
use crate::dns::{
    build_dns_reply, detect_lan_ipv4, is_allowed_guide_domain, is_blocked_sony_domain,
};
use crate::elnino_offline::{
    build_appcache_manifest, build_complete_sentinel_json, build_offline_bundle_manifest,
    collect_elnino_files, detect_payload_manager_filename, is_ps5_fw_supported,
    parse_ps5_fw_from_ua, patch_installer_elf_host_url, render_installer_progress_html,
    render_pointer_landing_html, sanitize_relative_path, transform_elnino_index_html,
    transform_elnino_main_js, ELNINO_LOCAL_PAYLOADS_DIR, ELNINO_TILE_ICON_PNG,
    ELNINO_TILE_ICON_SVG, ELNINO_TILE_TITLE_ID,
};
use crate::http::{
    build_self_signed_tls_config, mime_for_path, read_http_request, resolve_safe_www_path,
    write_http_response, write_http_response_with_cache,
};
use crate::payloads;
use crate::APP_USER_AGENT;

const RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/itsPLK/ps5-webkit-autoloader/releases/latest";
const ELNINO_COMMITS_MAIN_URL: &str = "https://api.github.com/repos/BreadJS/elnino/commits/main";
const ELNINO_MAIN_ZIPBALL_URL: &str = "https://api.github.com/repos/BreadJS/elnino/zipball/main";
const WEBKITTY_COMMITS_MAIN_URL: &str =
    "https://api.github.com/repos/ArabPixel/WebKitty/commits/main";
const WEBKITTY_MAIN_ZIPBALL_URL: &str =
    "https://api.github.com/repos/ArabPixel/WebKitty/zipball/main";
const NANODNS_RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/drakmor/nanoDNS/releases/latest";
const PS5_PAYLOAD_REPO_JSON_URL: &str =
    "https://raw.githubusercontent.com/PSPackForge/ps5-payload-repo/main/payloads.json";
const PS4_NANODNS_FALLBACK_URL: &str =
    "https://github.com/PSPackForge/ps5-payload-repo/releases/download/payloads-mirror/nanodns-ps4_0.4.elf";
const PS4_HELPER_LATEST_URL: &str =
    "https://pspackforge.com/downloads/latest/PSPackForge-Helper-PS4.elf";
const PS5_HELPER_LATEST_URL: &str =
    "https://pspackforge.com/downloads/latest/PSPackForge-Helper.elf";
const ELNINO_INSTALLER_LATEST_URL: &str =
    "https://pspackforge.com/downloads/latest/PSPackForge-ElNino-Installer.elf";
const ZFTPD_RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/seregonwar/zftpd/releases/latest";
const MAX_LOG_LINES: usize = 300;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JailbreakHostStatus {
    pub running: bool,
    pub lan_ip: String,
    pub dns_port: u16,
    pub http_port: u16,
    pub https_port: u16,
    pub version: Option<String>,
    pub assets_ready: bool,
    pub www_file_count: usize,
    pub installer_elf_path: Option<String>,
    pub synced_at: Option<String>,
    pub error: Option<String>,
    pub logs: Vec<String>,
    pub elnino_version: Option<String>,
    pub elnino_ready: bool,
    pub elnino_file_count: usize,
    pub elnino_synced_at: Option<String>,
    pub elnino_supported_firmwares: Vec<String>,
    pub elnino_wip_firmwares: Vec<String>,
    pub webkitty_version: Option<String>,
    pub webkitty_ready: bool,
    pub webkitty_file_count: usize,
    pub webkitty_synced_at: Option<String>,
    pub config: HostConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AutoloaderManifest {
    version: String,
    synced_at: String,
    installer_elf_path: Option<String>,
    www_file_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RepoBundleManifest {
    version: String,
    synced_at: String,
    file_count: usize,
    #[serde(default)]
    supported_firmwares: Vec<String>,
    #[serde(default)]
    wip_firmwares: Vec<String>,
}

pub struct JailbreakHostManager {
    data_dir: PathBuf,
    running: Mutex<bool>,
    dns_port: Mutex<u16>,
    http_port: Mutex<u16>,
    https_port: Mutex<u16>,
    advertise_ip: Mutex<String>,
    last_error: Mutex<Option<String>>,
    logs: Mutex<VecDeque<String>>,
    shutdown_tx: Mutex<Option<watch::Sender<bool>>>,
    pfctl_active: Mutex<bool>,
    config: RwLock<HostConfig>,
    elnino_elfldr_notify: Arc<Notify>,
    autoloader_visit_notify: Arc<Notify>,
}

impl JailbreakHostManager {
    pub fn new(data_dir: PathBuf) -> Self {
        let cfg_path = data_dir.join("host-config.json");
        let initial_cfg = fs::read_to_string(&cfg_path)
            .ok()
            .and_then(|s| serde_json::from_str::<HostConfig>(&s).ok())
            .unwrap_or_default();
        Self {
            data_dir,
            running: Mutex::new(false),
            dns_port: Mutex::new(53),
            http_port: Mutex::new(80),
            https_port: Mutex::new(443),
            advertise_ip: Mutex::new(detect_lan_ipv4().to_string()),
            last_error: Mutex::new(None),
            logs: Mutex::new(VecDeque::with_capacity(MAX_LOG_LINES)),
            shutdown_tx: Mutex::new(None),
            pfctl_active: Mutex::new(false),
            config: RwLock::new(initial_cfg),
            elnino_elfldr_notify: Arc::new(Notify::new()),
            autoloader_visit_notify: Arc::new(Notify::new()),
        }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    fn www_dir(&self) -> PathBuf {
        self.data_dir.join("www")
    }

    fn manifest_path(&self) -> PathBuf {
        self.data_dir.join("manifest.json")
    }

    fn elnino_dir(&self) -> PathBuf {
        self.data_dir.join("elnino")
    }

    fn elnino_manifest_path(&self) -> PathBuf {
        self.data_dir.join("elnino-manifest.json")
    }

    fn webkitty_dir(&self) -> PathBuf {
        self.data_dir.join("webkitty")
    }

    fn webkitty_manifest_path(&self) -> PathBuf {
        self.data_dir.join("webkitty-manifest.json")
    }

    fn config_path(&self) -> PathBuf {
        self.data_dir.join("host-config.json")
    }

    pub async fn push_log(&self, line: String) {
        let ts = chrono::Local::now().format("%H:%M:%S");
        let formatted = format!("[{ts}] {line}");
        let mut logs = self.logs.lock().await;
        if logs.len() >= MAX_LOG_LINES {
            logs.pop_front();
        }
        logs.push_back(formatted);
    }

    pub async fn clear_logs(&self) {
        self.logs.lock().await.clear();
    }

    pub async fn set_config(&self, cfg: HostConfig) -> Result<JailbreakHostStatus, String> {
        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;
        let json = serde_json::to_string_pretty(&cfg)
            .map_err(|e| format!("Failed serializing host config: {e}"))?;
        fs::write(self.config_path(), json)
            .map_err(|e| format!("Failed writing host-config.json: {e}"))?;
        *self.config.write().await = cfg;
        Ok(self.status().await)
    }

    pub async fn status(&self) -> JailbreakHostStatus {
        let config = self.config.read().await.clone();

        let manifest = fs::read_to_string(self.manifest_path())
            .ok()
            .and_then(|s| serde_json::from_str::<AutoloaderManifest>(&s).ok());
        let www_exists = self.www_dir().join("index.html").is_file();
        let www_file_count = manifest.as_ref().map(|m| m.www_file_count).unwrap_or(0);
        let installer_elf_path = manifest
            .as_ref()
            .and_then(|m| m.installer_elf_path.clone())
            .filter(|p| Path::new(p).is_file());

        let elnino_manifest = fs::read_to_string(self.elnino_manifest_path())
            .ok()
            .and_then(|s| serde_json::from_str::<RepoBundleManifest>(&s).ok());
        let elnino_exists = self.elnino_dir().join("index.html").is_file();
        let elnino_file_count = elnino_manifest.as_ref().map(|m| m.file_count).unwrap_or(0);
        let elnino_ready = elnino_exists && elnino_file_count > 0;
        let elnino_supported_firmwares = elnino_manifest
            .as_ref()
            .map(|m| m.supported_firmwares.clone())
            .unwrap_or_default();
        let elnino_wip_firmwares = elnino_manifest
            .as_ref()
            .map(|m| m.wip_firmwares.clone())
            .unwrap_or_default();

        let webkitty_manifest = fs::read_to_string(self.webkitty_manifest_path())
            .ok()
            .and_then(|s| serde_json::from_str::<RepoBundleManifest>(&s).ok());
        let webkitty_exists = self.webkitty_dir().join("index.html").is_file();
        let webkitty_file_count = webkitty_manifest
            .as_ref()
            .map(|m| m.file_count)
            .unwrap_or(0);
        let webkitty_ready = webkitty_exists && webkitty_file_count > 0;

        let mode_ready = match config.host_mode {
            HostMode::Elnino => elnino_ready,
            HostMode::Webkitty => webkitty_ready,
            HostMode::Autoloader => www_exists && www_file_count > 0,
        };

        JailbreakHostStatus {
            running: *self.running.lock().await,
            lan_ip: self.advertise_ip.lock().await.clone(),
            dns_port: *self.dns_port.lock().await,
            http_port: *self.http_port.lock().await,
            https_port: *self.https_port.lock().await,
            version: manifest.as_ref().map(|m| m.version.clone()),
            assets_ready: mode_ready,
            www_file_count,
            installer_elf_path,
            synced_at: manifest.map(|m| m.synced_at),
            error: self.last_error.lock().await.clone(),
            logs: self.logs.lock().await.iter().cloned().collect(),
            elnino_version: elnino_manifest.as_ref().map(|m| m.version.clone()),
            elnino_ready,
            elnino_file_count,
            elnino_synced_at: elnino_manifest.map(|m| m.synced_at),
            elnino_supported_firmwares,
            elnino_wip_firmwares,
            webkitty_version: webkitty_manifest.as_ref().map(|m| m.version.clone()),
            webkitty_ready,
            webkitty_file_count,
            webkitty_synced_at: webkitty_manifest.map(|m| m.synced_at),
            config,
        }
    }

    pub async fn sync_mode(&self, mode: HostMode) -> Result<JailbreakHostStatus, String> {
        match mode {
            HostMode::Autoloader => self.sync_autoloader().await,
            HostMode::Elnino => self.sync_elnino().await,
            HostMode::Webkitty => self.sync_webkitty().await,
        }
    }

    pub async fn sync_autoloader(&self) -> Result<JailbreakHostStatus, String> {
        self.push_log("Fetching latest itsPLK/ps5-webkit-autoloader release...".to_string())
            .await;

        let client = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;

        let release: serde_json::Value = client
            .get(RELEASES_LATEST_URL)
            .send()
            .await
            .map_err(|e| format!("Failed querying GitHub releases: {e}"))?
            .error_for_status()
            .map_err(|e| format!("GitHub releases returned error: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;

        let version = release
            .get("tag_name")
            .and_then(|v| v.as_str())
            .unwrap_or("latest")
            .trim_start_matches('v')
            .to_string();

        let assets = release
            .get("assets")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "Release contains no assets".to_string())?;

        let mut host_py_url: Option<String> = None;
        let mut elf_url: Option<(String, String)> = None;

        for asset in assets {
            let Some(name) = asset.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(url) = asset.get("browser_download_url").and_then(|v| v.as_str()) else {
                continue;
            };
            if name.starts_with("webkit-autoloader-host") && name.ends_with(".py") {
                host_py_url = Some(url.to_string());
            } else if name.starts_with("webkit-autoloader-installer") && name.ends_with(".elf") {
                elf_url = Some((name.to_string(), url.to_string()));
            }
        }

        let host_url = host_py_url.ok_or_else(|| {
            "Could not find webkit-autoloader-host_*.py in latest release".to_string()
        })?;

        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;

        self.push_log(format!("Downloading WebKit Autoloader v{version}..."))
            .await;
        let host_script = client
            .get(&host_url)
            .send()
            .await
            .map_err(|e| format!("Failed downloading host bundle: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Host bundle download failed: {e}"))?
            .text()
            .await
            .map_err(|e| format!("Failed reading host bundle text: {e}"))?;

        let www_dir = self.www_dir();
        if www_dir.exists() {
            let _ = fs::remove_dir_all(&www_dir);
        }
        fs::create_dir_all(&www_dir).map_err(|e| format!("Failed creating www dir: {e}"))?;

        let extracted_count = extract_embedded_zip_from_host_script(&host_script, &www_dir)?;
        self.push_log(format!(
            "Extracted {extracted_count} WebKit Autoloader files."
        ))
        .await;

        let mut installer_path_str: Option<String> = None;
        if let Some((elf_name, url)) = elf_url {
            self.push_log(format!("Downloading {elf_name}...")).await;
            let bytes = client
                .get(&url)
                .send()
                .await
                .map_err(|e| format!("Failed downloading {elf_name}: {e}"))?
                .error_for_status()
                .map_err(|e| format!("Installer ELF download failed: {e}"))?
                .bytes()
                .await
                .map_err(|e| format!("Failed reading installer ELF bytes: {e}"))?;
            let dest = self.data_dir.join(&elf_name);
            fs::write(&dest, &bytes).map_err(|e| format!("Failed saving {elf_name}: {e}"))?;
            installer_path_str = Some(dest.to_string_lossy().to_string());
        }

        let manifest = AutoloaderManifest {
            version: version.clone(),
            synced_at: chrono::Utc::now().to_rfc3339(),
            installer_elf_path: installer_path_str,
            www_file_count: extracted_count,
        };
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("Failed serializing manifest: {e}"))?;
        fs::write(self.manifest_path(), manifest_json)
            .map_err(|e| format!("Failed writing manifest.json: {e}"))?;

        *self.last_error.lock().await = None;
        self.push_log(format!(
            "Sync complete: WebKit Autoloader v{version} ready ({extracted_count} files)."
        ))
        .await;
        Ok(self.status().await)
    }

    pub async fn sync_elnino(&self) -> Result<JailbreakHostStatus, String> {
        self.push_log("Fetching latest BreadJS/elnino bundle (main)...".to_string())
            .await;

        let client = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;

        let version = match client
            .get(ELNINO_COMMITS_MAIN_URL)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => resp
                .json::<serde_json::Value>()
                .await
                .ok()
                .and_then(|j| {
                    j.get("sha")
                        .and_then(|s| s.as_str())
                        .map(|s| s.chars().take(7).collect::<String>())
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "main".to_string()),
            _ => "main".to_string(),
        };

        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;

        self.push_log(format!("Downloading ElNino bundle ({version})..."))
            .await;
        let zip_bytes = client
            .get(ELNINO_MAIN_ZIPBALL_URL)
            .send()
            .await
            .map_err(|e| format!("Failed downloading ElNino zipball: {e}"))?
            .error_for_status()
            .map_err(|e| format!("ElNino zipball download failed: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Failed reading ElNino zipball bytes: {e}"))?;

        let elnino_dir = self.elnino_dir();
        if elnino_dir.exists() {
            let _ = fs::remove_dir_all(&elnino_dir);
        }
        fs::create_dir_all(&elnino_dir)
            .map_err(|e| format!("Failed creating elnino dir: {e}"))?;

        let extracted = extract_elnino_zipball_assets(&zip_bytes, &elnino_dir)?;
        let manifest = RepoBundleManifest {
            version: version.clone(),
            synced_at: chrono::Utc::now().to_rfc3339(),
            file_count: extracted.file_count,
            supported_firmwares: extracted.supported_firmwares,
            wip_firmwares: extracted.wip_firmwares,
        };
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("Failed serializing elnino manifest: {e}"))?;
        fs::write(self.elnino_manifest_path(), manifest_json)
            .map_err(|e| format!("Failed writing elnino-manifest.json: {e}"))?;

        *self.last_error.lock().await = None;
        self.push_log(format!(
            "ElNino sync complete: {version} ready ({} files).",
            manifest.file_count
        ))
        .await;
        Ok(self.status().await)
    }

    pub async fn sync_webkitty(&self) -> Result<JailbreakHostStatus, String> {
        self.push_log("Fetching latest ArabPixel/WebKitty bundle (main)...".to_string())
            .await;

        let client = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;

        let version = match client
            .get(WEBKITTY_COMMITS_MAIN_URL)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => resp
                .json::<serde_json::Value>()
                .await
                .ok()
                .and_then(|j| {
                    j.get("sha")
                        .and_then(|s| s.as_str())
                        .map(|s| s.chars().take(7).collect::<String>())
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "main".to_string()),
            _ => "main".to_string(),
        };

        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;

        self.push_log(format!("Downloading WebKitty bundle ({version})..."))
            .await;
        let zip_bytes = client
            .get(WEBKITTY_MAIN_ZIPBALL_URL)
            .send()
            .await
            .map_err(|e| format!("Failed downloading WebKitty zipball: {e}"))?
            .error_for_status()
            .map_err(|e| format!("WebKitty zipball download failed: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Failed reading WebKitty zipball bytes: {e}"))?;

        let webkitty_dir = self.webkitty_dir();
        if webkitty_dir.exists() {
            let _ = fs::remove_dir_all(&webkitty_dir);
        }
        fs::create_dir_all(&webkitty_dir)
            .map_err(|e| format!("Failed creating webkitty dir: {e}"))?;

        let extracted_count = extract_webkitty_zipball_assets(&zip_bytes, &webkitty_dir)?;
        let manifest = RepoBundleManifest {
            version: version.clone(),
            synced_at: chrono::Utc::now().to_rfc3339(),
            file_count: extracted_count,
            supported_firmwares: Vec::new(),
            wip_firmwares: Vec::new(),
        };
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("Failed serializing webkitty manifest: {e}"))?;
        fs::write(self.webkitty_manifest_path(), manifest_json)
            .map_err(|e| format!("Failed writing webkitty-manifest.json: {e}"))?;

        *self.last_error.lock().await = None;
        self.push_log(format!(
            "WebKitty sync complete: {version} ready ({extracted_count} files)."
        ))
        .await;
        Ok(self.status().await)
    }

    pub async fn start(
        self: &Arc<Self>,
        dns_port: u16,
        http_port: u16,
        https_port: u16,
        advertise_ip: Option<String>,
        custom_www_dir: Option<PathBuf>,
    ) -> Result<JailbreakHostStatus, String> {
        if *self.running.lock().await {
            return Ok(self.status().await);
        }

        let cfg = self.config.read().await.clone();
        let www_dir = match custom_www_dir {
            Some(dir) => dir,
            None => match cfg.host_mode {
                HostMode::Elnino => self.elnino_dir(),
                HostMode::Webkitty => self.webkitty_dir(),
                HostMode::Autoloader => self.www_dir(),
            },
        };
        if !www_dir.join("index.html").is_file() {
            return Err(match cfg.host_mode {
                HostMode::Elnino => {
                    "ElNino assets not downloaded yet. Sync ElNino first (or pass --www-dir)."
                        .to_string()
                }
                HostMode::Webkitty => {
                    "WebKitty assets not downloaded yet. Sync WebKitty first (or pass --www-dir)."
                        .to_string()
                }
                HostMode::Autoloader => {
                    "WebKit Autoloader assets not downloaded yet. Sync Autoloader first (or pass --www-dir)."
                        .to_string()
                }
            });
        }

        let lan_ip_str = advertise_ip
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| detect_lan_ipv4().to_string());
        let lan_ip: Ipv4Addr = lan_ip_str
            .parse()
            .map_err(|_| format!("Invalid IPv4 address: {lan_ip_str}"))?;

        self.push_log(format!(
            "Starting server ({}, DNS :{dns_port}, HTTP :{http_port}, HTTPS :{https_port})...",
            cfg.host_mode.display_name()
        ))
        .await;

        let tls_config = match build_self_signed_tls_config(&lan_ip_str) {
            Ok(c) => c,
            Err(err) => {
                *self.last_error.lock().await = Some(err.clone());
                self.push_log(format!("ERROR: {err}")).await;
                return Err(err);
            }
        };
        let tls_acceptor = TlsAcceptor::from(tls_config);

        let mut bind_dns_port = dns_port;
        let mut bind_http_port = http_port;
        let mut bind_https_port = https_port;
        let mut used_pfctl = false;

        let dns_sock = match UdpSocket::bind(("0.0.0.0", bind_dns_port)).await {
            Ok(s) => s,
            Err(e)
                if e.kind() == std::io::ErrorKind::PermissionDenied
                    && cfg!(target_os = "macos") =>
            {
                self.push_log(
                    "Ports < 1024 require elevation on macOS. Requesting Administrator permission for pfctl port forwarding (53/80/443 -> 1053/8080/8443)...".to_string(),
                )
                .await;
                bind_dns_port = if dns_port < 1024 { 1053 } else { dns_port };
                bind_http_port = if http_port < 1024 { 8080 } else { http_port };
                bind_https_port = if https_port < 1024 { 8443 } else { https_port };
                if let Err(pf_err) = enable_macos_pfctl_redirect(
                    &lan_ip_str,
                    dns_port,
                    bind_dns_port,
                    http_port,
                    bind_http_port,
                    https_port,
                    bind_https_port,
                )
                .await
                {
                    *self.last_error.lock().await = Some(pf_err.clone());
                    self.push_log(format!("ERROR: {pf_err}")).await;
                    return Err(pf_err);
                }
                used_pfctl = true;
                match UdpSocket::bind(("0.0.0.0", bind_dns_port)).await {
                    Ok(s) => s,
                    Err(e2) => {
                        let err = format_bind_error("DNS", bind_dns_port, e2);
                        *self.last_error.lock().await = Some(err.clone());
                        self.push_log(format!("ERROR: {err}")).await;
                        return Err(err);
                    }
                }
            }
            Err(e) => {
                let err = format_bind_error("DNS", bind_dns_port, e);
                *self.last_error.lock().await = Some(err.clone());
                self.push_log(format!("ERROR: {err}")).await;
                return Err(err);
            }
        };

        let http_listener = match TcpListener::bind(("0.0.0.0", bind_http_port)).await {
            Ok(l) => l,
            Err(e) => {
                let err = format_bind_error("HTTP", bind_http_port, e);
                *self.last_error.lock().await = Some(err.clone());
                self.push_log(format!("ERROR: {err}")).await;
                return Err(err);
            }
        };
        let https_listener = match TcpListener::bind(("0.0.0.0", bind_https_port)).await {
            Ok(l) => l,
            Err(e) => {
                let err = format_bind_error("HTTPS", bind_https_port, e);
                *self.last_error.lock().await = Some(err.clone());
                self.push_log(format!("ERROR: {err}")).await;
                return Err(err);
            }
        };

        let (tx, rx) = watch::channel(false);
        *self.shutdown_tx.lock().await = Some(tx);
        *self.pfctl_active.lock().await = used_pfctl;
        *self.dns_port.lock().await = dns_port;
        *self.http_port.lock().await = http_port;
        *self.https_port.lock().await = https_port;
        *self.advertise_ip.lock().await = lan_ip_str.clone();
        *self.last_error.lock().await = None;
        *self.running.lock().await = true;

        self.push_log(format!(
            "Jailbreak server started (DNS :{dns_port}, HTTP :{http_port}, HTTPS :{https_port}) advertising {lan_ip_str}"
        ))
        .await;

        // DNS task
        let mgr_dns = Arc::clone(self);
        let mut rx_dns = rx.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 1500];
            loop {
                tokio::select! {
                    _ = rx_dns.changed() => break,
                    res = dns_sock.recv_from(&mut buf) => {
                        let Ok((len, peer)) = res else { continue; };
                        if let Some((qname, qtype, reply)) = build_dns_reply(&buf[..len], lan_ip) {
                            let _ = dns_sock.send_to(&reply, peer).await;
                            if is_allowed_guide_domain(&qname) && qtype == 1 {
                                mgr_dns.push_log(format!("[DNS] {qname} -> {lan_ip}")).await;
                            } else if is_blocked_sony_domain(&qname) {
                                mgr_dns.push_log(format!("[DNS] BLOCKED (Sony) {qname}")).await;
                            } else if qtype == 1 {
                                mgr_dns.push_log(format!("[DNS] BLOCKED (Offline) {qname}")).await;
                            }
                        }
                    }
                }
            }
        });

        // HTTP task
        let mgr_http = Arc::clone(self);
        let www_http = www_dir.clone();
        let mut rx_http = rx.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = rx_http.changed() => break,
                    res = http_listener.accept() => {
                        let Ok((stream, _peer)) = res else { continue; };
                        let root = www_http.clone();
                        let mgr = Arc::clone(&mgr_http);
                        tokio::spawn(async move {
                            let _ = handle_http_connection(stream, &root, "HTTP", &mgr).await;
                        });
                    }
                }
            }
        });

        // HTTPS task
        let mgr_https = Arc::clone(self);
        let www_https = www_dir;
        let mut rx_https = rx;
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = rx_https.changed() => break,
                    res = https_listener.accept() => {
                        let Ok((stream, _peer)) = res else { continue; };
                        let acceptor = tls_acceptor.clone();
                        let root = www_https.clone();
                        let mgr = Arc::clone(&mgr_https);
                        tokio::spawn(async move {
                            if let Ok(tls_stream) = acceptor.accept(stream).await {
                                let _ = handle_http_connection(tls_stream, &root, "HTTPS", &mgr).await;
                            }
                        });
                    }
                }
            }
        });

        Ok(self.status().await)
    }

    pub async fn stop(&self) -> JailbreakHostStatus {
        if let Some(tx) = self.shutdown_tx.lock().await.take() {
            let _ = tx.send(true);
        }
        if *self.pfctl_active.lock().await {
            *self.pfctl_active.lock().await = false;
            disable_macos_pfctl_redirect().await;
        }
        *self.running.lock().await = false;
        self.push_log("Jailbreak server stopped.".to_string()).await;
        self.status().await
    }

    pub async fn send_custom_payload(
        &self,
        mode: &str,
        host: &str,
        port: u16,
        file_path: &Path,
    ) -> Result<String, String> {
        let msg = send_elf_file("custom payload", file_path, mode, host, port).await?;
        self.push_log(msg.clone()).await;
        Ok(msg)
    }

    pub async fn send_installer_elf(
        &self,
        mode: &str,
        host: &str,
        port: u16,
    ) -> Result<String, String> {
        let status = self.status().await;
        let elf_path = status.installer_elf_path.ok_or_else(|| {
            "Installer ELF not downloaded yet. Sync WebKit Autoloader first.".to_string()
        })?;
        let msg = send_elf_file(
            "WebKit Autoloader installer",
            Path::new(&elf_path),
            mode,
            host,
            port,
        )
        .await?;
        self.push_log(msg.clone()).await;
        Ok(msg)
    }

    pub async fn send_nanodns_elf(
        &self,
        mode: &str,
        host: &str,
        port: u16,
    ) -> Result<String, String> {
        let msg = if mode == "binloader" {
            let elf = self.ensure_ps4_nanodns_elf().await?;
            let bytes = payloads::send_raw_elf(host, port, &elf).await?;
            format!("Sent nanoDNS (PS4) ({bytes} bytes) to {host}:{port} via BinLoader")
        } else {
            let elf = self.ensure_ps5_nanodns_elf().await?;
            send_elf_file("nanoDNS (PS5)", &elf, mode, host, port).await?
        };
        self.push_log(msg.clone()).await;
        Ok(msg)
    }

    pub async fn send_zftpd_elf(
        &self,
        mode: &str,
        host: &str,
        port: u16,
    ) -> Result<String, String> {
        let elf = self.ensure_zftpd_elf().await?;
        let msg = send_elf_file("zftpd (PS5)", &elf, mode, host, port).await?;
        self.push_log(msg.clone()).await;
        Ok(msg)
    }

    pub async fn send_ps4_helper_elf(&self, host: &str, port: u16) -> Result<String, String> {
        let elf = self.ensure_ps4_helper_elf().await?;
        let bytes = payloads::send_raw_elf(host, port, &elf).await?;
        let msg = format!(
            "[PS4 Helper] Sent PSPackForge-Helper-PS4.elf ({bytes} bytes) to {host}:{port} — Helper (:7773) + yield-safe RPI (:12800) active."
        );
        self.push_log(msg.clone()).await;
        Ok(msg)
    }

    pub async fn send_ps5_helper_elf(
        &self,
        mode: &str,
        host: &str,
        port: u16,
    ) -> Result<String, String> {
        let elf = self.ensure_ps5_helper_elf().await?;
        let msg = send_elf_file("PSPackForge PS5 Helper (:7773)", &elf, mode, host, port).await?;
        self.push_log(msg.clone()).await;
        Ok(msg)
    }

    /// Pushes the clean-room `PSPackForge-ElNino-Installer.elf` to the PS5 after
    /// patching in this PC's live `/pspf-offline` LAN URL so the console fetches
    /// the user's runtime-synced `BreadJS/elnino` files, caches them into PS5
    /// WebKit AppCache on `127.0.0.1:18183`, and installs the **ElNino Offline**
    /// Media-tab app tile (`PSPF00014`).
    pub async fn send_elnino_offline_installer_elf(
        &self,
        mode: &str,
        host: &str,
        port: u16,
    ) -> Result<String, String> {
        let status = self.status().await;
        if !status.elnino_ready {
            return Err(
                "ElNino assets are not synced yet. Switch to ElNino mode and click Sync first."
                    .to_string(),
            );
        }
        if !status.running {
            return Err(
                "Start the Jailbreak Host server first so the PS5 installer can fetch your synced ElNino files over LAN."
                    .to_string(),
            );
        }

        let elf_path = self.ensure_elnino_installer_elf().await?;
        let mut elf_bytes = tokio::fs::read(&elf_path)
            .await
            .map_err(|e| format!("Failed reading {}: {e}", elf_path.display()))?;
        let base_url = format!("http://{}:{}/pspf-offline", status.lan_ip, status.http_port);
        patch_installer_elf_host_url(&mut elf_bytes, &base_url)?;

        let msg = match mode {
            "raw" | "elfldr" | "binloader" => {
                let bytes = payloads::send_raw_elf_bytes(host, port, &elf_bytes).await?;
                format!(
                    "[ElNino Offline] Sent PSPackForge-ElNino-Installer.elf ({bytes} bytes) to {host}:{port} -> syncing BreadJS/elnino from {base_url} for Media-tab app {ELNINO_TILE_TITLE_ID}."
                )
            }
            "payload_manager" | "payload-manager" => {
                let res = payloads::upload_and_launch_payload_manager_bytes(
                    host,
                    port,
                    "PSPackForge-ElNino-Installer.elf",
                    elf_bytes,
                )
                .await?;
                format!(
                    "[ElNino Offline] {res} (source: {base_url}, Media-tab tile {ELNINO_TILE_TITLE_ID})."
                )
            }
            other => return Err(format!("Unsupported send mode: {other}")),
        };
        self.push_log(msg.clone()).await;
        Ok(msg)
    }

    async fn ensure_elnino_installer_elf(&self) -> Result<PathBuf, String> {
        // 1. Check local build in `ps5-elnino-installer/` (handy for local testing).
        let local_dev = PathBuf::from("ps5-elnino-installer/PSPackForge-ElNino-Installer.elf");
        if local_dev.is_file() {
            if let Ok(head) = fs::read(&local_dev) {
                if head.len() >= 4 && &head[..4] == b"\x7fELF" {
                    self.push_log(format!(
                        "[ElNino Offline] Using local build at {}",
                        local_dev.display()
                    ))
                    .await;
                    return Ok(local_dev);
                }
            }
        }
        // 2. Fetch/cache official release from pspackforge.com/downloads/latest/.
        self.fetch_or_cache_official_helper(
            "PSPackForge-ElNino-Installer.elf",
            ELNINO_INSTALLER_LATEST_URL,
            "PSPackForge ElNino Offline Installer (Media-tab app PSPF00014)",
        )
        .await
        .map_err(|e| {
            format!(
                "{e} If building from source, compile `ps5-elnino-installer` with ps5-payload-sdk (or download from CI artifacts) and place PSPackForge-ElNino-Installer.elf in {}.",
                self.data_dir.display()
            )
        })
    }

    pub async fn send_webkitty_bin(
        &self,
        payload_key: &str,
        host: &str,
        port: u16,
    ) -> Result<String, String> {
        if payload_key == "ps4_helper" {
            return self.send_ps4_helper_elf(host, port).await;
        }

        let bins_dir = self.webkitty_dir().join("includes/payloads/Bins");
        if !bins_dir.is_dir() {
            return Err("WebKitty assets are not synced yet. Sync WebKitty first.".to_string());
        }

        let include_helper = payload_key == "essential_bundle";
        let targets: Vec<(&str, &str)> = match payload_key {
            "disable_updates" => vec![("Disable Updates", "ps4-disable-updates.bin")],
            "ps4_websrv" => vec![("PS4-Websrv", "ps4-websrv.bin")],
            "history_blocker" => vec![("History Blocker", "ps4-history-blocker.bin")],
            "essential_bundle" => vec![
                ("Disable Updates", "ps4-disable-updates.bin"),
                ("PS4-Websrv", "ps4-websrv.bin"),
            ],
            other => return Err(format!("Unsupported WebKitty payload key: {other}")),
        };

        let mut sent_names = Vec::new();
        for (idx, (label, filename)) in targets.iter().enumerate() {
            if idx > 0 {
                tokio::time::sleep(Duration::from_millis(350)).await;
            }
            let path = bins_dir.join(filename);
            if !path.is_file() {
                return Err(format!(
                    "Missing {filename} in synced WebKitty bundle. Re-sync WebKitty."
                ));
            }
            let bytes = payloads::send_raw_elf(host, port, &path).await?;
            let line = format!("[WebKitty] Sent {label} ({filename}, {bytes} bytes) to {host}:{port}");
            self.push_log(line).await;
            sent_names.push(*label);
        }

        if include_helper {
            tokio::time::sleep(Duration::from_millis(350)).await;
            self.send_ps4_helper_elf(host, port).await?;
            sent_names.push("PS4 Helper (:7773 + RPI :12800)");
        }

        Ok(format!(
            "Sent {} to {host}:{port} via BinLoader.",
            sent_names.join(" + ")
        ))
    }

    async fn ensure_ps4_helper_elf(&self) -> Result<PathBuf, String> {
        self.fetch_or_cache_official_helper(
            "PSPackForge-Helper-PS4.elf",
            PS4_HELPER_LATEST_URL,
            "PS4 Helper (:7773 + built-in RPI :12800)",
        )
        .await
    }

    async fn ensure_ps5_helper_elf(&self) -> Result<PathBuf, String> {
        self.fetch_or_cache_official_helper(
            "PSPackForge-Helper.elf",
            PS5_HELPER_LATEST_URL,
            "PS5 Helper (:7773)",
        )
        .await
    }

    async fn fetch_or_cache_official_helper(
        &self,
        filename: &str,
        url: &str,
        label: &str,
    ) -> Result<PathBuf, String> {
        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;
        let target = self.data_dir.join(filename);
        let has_cache = target.is_file()
            && fs::metadata(&target).map(|m| m.len() > 0).unwrap_or(false);

        self.push_log(format!("Fetching latest official {label} from {url}..."))
            .await;
        let client = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;

        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let bytes = resp
                    .bytes()
                    .await
                    .map_err(|e| format!("Failed reading {filename} bytes: {e}"))?;
                if bytes.len() < 4 || &bytes[..4] != b"\x7fELF" {
                    if has_cache {
                        self.push_log(format!(
                            "Upstream {filename} was not a valid ELF; using cached local copy."
                        ))
                        .await;
                        return Ok(target);
                    }
                    return Err(format!("Downloaded {filename} is not a valid ELF binary."));
                }
                fs::write(&target, &bytes)
                    .map_err(|e| format!("Failed saving {filename}: {e}"))?;
                self.push_log(format!("Cached {filename} ({} bytes).", bytes.len()))
                    .await;
                Ok(target)
            }
            Ok(resp) if has_cache => {
                self.push_log(format!(
                    "Could not refresh {filename} (HTTP {}); using cached copy.",
                    resp.status()
                ))
                .await;
                Ok(target)
            }
            Err(_) if has_cache => {
                self.push_log(format!(
                    "Offline — using cached {filename} from local data folder."
                ))
                .await;
                Ok(target)
            }
            Ok(resp) => Err(format!(
                "Failed downloading {filename} from pspackforge.com (HTTP {}).",
                resp.status()
            )),
            Err(e) => Err(format!("Failed downloading {filename}: {e}")),
        }
    }

    async fn ensure_ps5_nanodns_elf(&self) -> Result<PathBuf, String> {
        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;
        let target = self.data_dir.join("nanodns.elf");
        if target.is_file() && fs::metadata(&target).map(|m| m.len() > 0).unwrap_or(false) {
            return Ok(target);
        }
        self.push_log("Fetching latest drakmor/nanoDNS release from GitHub...".to_string())
            .await;
        let client = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;
        let release: serde_json::Value = client
            .get(NANODNS_RELEASES_LATEST_URL)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| format!("Failed querying nanoDNS release: {e}"))?
            .error_for_status()
            .map_err(|e| format!("GitHub API error for nanoDNS: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Invalid nanoDNS release JSON: {e}"))?;
        let asset_url = release
            .get("assets")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter().find(|a| {
                    a.get("name")
                        .and_then(|n| n.as_str())
                        .map(|n| n.eq_ignore_ascii_case("nanodns.elf"))
                        .unwrap_or(false)
                })
            })
            .and_then(|a| a.get("browser_download_url").and_then(|u| u.as_str()))
            .ok_or_else(|| "Latest nanoDNS release did not contain nanodns.elf".to_string())?;
        let bytes = client
            .get(asset_url)
            .send()
            .await
            .map_err(|e| format!("Failed downloading nanodns.elf: {e}"))?
            .error_for_status()
            .map_err(|e| format!("nanoDNS download error: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Failed reading nanodns.elf bytes: {e}"))?;
        fs::write(&target, &bytes).map_err(|e| format!("Failed saving nanodns.elf: {e}"))?;
        self.push_log(format!("Cached nanodns.elf ({} bytes).", bytes.len()))
            .await;
        Ok(target)
    }

    async fn ensure_ps4_nanodns_elf(&self) -> Result<PathBuf, String> {
        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;
        let target = self.data_dir.join("nanodns-ps4.elf");
        if target.is_file() && fs::metadata(&target).map(|m| m.len() > 0).unwrap_or(false) {
            return Ok(target);
        }
        self.push_log("Fetching nanoDNS (PS4) from PSPackForge/ps5-payload-repo...".to_string())
            .await;
        let client = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;
        let mut download_url = PS4_NANODNS_FALLBACK_URL.to_string();
        if let Ok(resp) = client.get(PS5_PAYLOAD_REPO_JSON_URL).send().await {
            if resp.status().is_success() {
                if let Ok(list) = resp.json::<Vec<serde_json::Value>>().await {
                    if let Some(u) = list
                        .iter()
                        .find(|item| item.get("id").and_then(|v| v.as_str()) == Some("nanodns-ps4"))
                        .and_then(|item| item.get("url").and_then(|v| v.as_str()))
                        .filter(|u| !u.trim().is_empty())
                    {
                        download_url = u.trim().to_string();
                    }
                }
            }
        }
        let bytes = client
            .get(&download_url)
            .send()
            .await
            .map_err(|e| format!("Failed downloading nanodns-ps4.elf: {e}"))?
            .error_for_status()
            .map_err(|e| format!("nanoDNS (PS4) download error: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Failed reading nanodns-ps4.elf bytes: {e}"))?;
        fs::write(&target, &bytes).map_err(|e| format!("Failed saving nanodns-ps4.elf: {e}"))?;
        self.push_log(format!("Cached nanodns-ps4.elf ({} bytes).", bytes.len()))
            .await;
        Ok(target)
    }

    async fn ensure_zftpd_elf(&self) -> Result<PathBuf, String> {
        fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed creating data dir: {e}"))?;
        let target = self.data_dir.join("zftpd-ps5.elf");
        if target.is_file() && fs::metadata(&target).map(|m| m.len() > 0).unwrap_or(false) {
            return Ok(target);
        }
        self.push_log("Fetching latest seregonwar/zftpd release from GitHub...".to_string())
            .await;
        let client = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;
        let release: serde_json::Value = client
            .get(ZFTPD_RELEASES_LATEST_URL)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| format!("Failed querying zftpd release: {e}"))?
            .error_for_status()
            .map_err(|e| format!("GitHub API error for zftpd: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Invalid zftpd release JSON: {e}"))?;
        let asset_url = release
            .get("assets")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter().find(|a| {
                    a.get("name")
                        .and_then(|n| n.as_str())
                        .map(|n| {
                            let lower = n.to_ascii_lowercase();
                            lower.starts_with("zftpd-ps5-")
                                && !lower.contains("zhttp")
                                && lower.ends_with(".elf")
                        })
                        .unwrap_or(false)
                })
            })
            .and_then(|a| a.get("browser_download_url").and_then(|u| u.as_str()))
            .ok_or_else(|| "Latest zftpd release did not contain zftpd-ps5-*.elf".to_string())?;
        let bytes = client
            .get(asset_url)
            .send()
            .await
            .map_err(|e| format!("Failed downloading zftpd-ps5.elf: {e}"))?
            .error_for_status()
            .map_err(|e| format!("zftpd download error: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Failed reading zftpd-ps5.elf bytes: {e}"))?;
        fs::write(&target, &bytes).map_err(|e| format!("Failed saving zftpd-ps5.elf: {e}"))?;
        self.push_log(format!("Cached zftpd-ps5.elf ({} bytes).", bytes.len()))
            .await;
        Ok(target)
    }
}

async fn send_elf_file(
    label: &str,
    elf_path: &Path,
    mode: &str,
    host: &str,
    port: u16,
) -> Result<String, String> {
    match mode {
        "raw" | "elfldr" | "binloader" => {
            let bytes = payloads::send_raw_elf(host, port, elf_path).await?;
            Ok(format!("Sent {label} ({bytes} bytes) to {host}:{port}"))
        }
        "payload_manager" | "payload-manager" => {
            payloads::upload_and_launch_payload_manager(host, port, elf_path).await
        }
        other => Err(format!("Unsupported send mode: {other}")),
    }
}

async fn handle_http_connection<S>(
    mut stream: S,
    root: &Path,
    proto: &str,
    mgr: &Arc<JailbreakHostManager>,
) -> std::io::Result<()>
where
    S: AsyncReadExt + AsyncWriteExt + Unpin,
{
    let Some(req) = read_http_request(&mut stream).await? else {
        return Ok(());
    };
    let method = req.method.as_str();
    let raw_path = req.raw_path.as_str();
    let user_agent = req.user_agent.as_deref();
    let clean_path = raw_path.split('?').next().unwrap_or("/");

    if clean_path.starts_with("/pspf-offline/") || clean_path == "/pspf-offline" {
        return handle_elnino_offline_route(
            stream,
            method,
            raw_path,
            clean_path,
            user_agent,
            proto,
            mgr,
            true,
        )
        .await;
    }

    if clean_path.starts_with("/offline/") || clean_path == "/offline" {
        return handle_elnino_offline_route(
            stream,
            method,
            raw_path,
            clean_path,
            user_agent,
            proto,
            mgr,
            false,
        )
        .await;
    }

    if clean_path.starts_with("/document/")
        && (clean_path.ends_with('/')
            || clean_path.ends_with(".html")
            || clean_path.ends_with(".htm"))
    {
        let redirect = format!(
            "HTTP/1.1 302 Found\r\nServer: {}\r\nLocation: /\r\nContent-Length: 0\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            crate::SERVER_HEADER
        );
        stream.write_all(redirect.as_bytes()).await?;
        stream.flush().await?;
        mgr.push_log(format!("[{proto}] {method} {raw_path} -> 302 /"))
            .await;
        return Ok(());
    }

    let (status_line, content_type, body) = match resolve_safe_www_path(root, clean_path)
        .and_then(|target| fs::read(&target).ok().map(|bytes| (target, bytes)))
    {
        Some((target, bytes)) => ("HTTP/1.1 200 OK", mime_for_path(&target), bytes),
        None => (
            "HTTP/1.1 404 Not Found",
            "text/plain; charset=utf-8",
            b"Not Found".to_vec(),
        ),
    };

    write_http_response(&mut stream, status_line, content_type, &body, method == "HEAD").await?;
    if status_line == "HTTP/1.1 200 OK" && method.eq_ignore_ascii_case("GET") {
        if clean_path == "/elfldr.elf" {
            mgr.elnino_elfldr_notify.notify_one();
        } else if clean_path == "/" || clean_path == "/index" || clean_path == "/index.html" {
            mgr.autoloader_visit_notify.notify_one();
        }
    }
    mgr.push_log(format!("[{proto}] {method} {raw_path} -> {status_line}"))
        .await;
    Ok(())
}

/// Serves clean-room offline AppCache & bundle endpoints for the user's
/// runtime-synced `BreadJS/elnino` directory:
/// - `for_ps5_installer = true` (`/pspf-offline/*`): consumed by
///   `PSPackForge-ElNino-Installer.elf` over LAN HTTP to stage files onto
///   `/data/pspackforge_elnino/` and serve loopback `127.0.0.1:18183`.
/// - `for_ps5_installer = false` (`/offline/*`): direct browser-cacheable
///   AppCache page served straight from the PC host.
#[allow(clippy::too_many_arguments)]
async fn handle_elnino_offline_route<S>(
    mut stream: S,
    method: &str,
    raw_path: &str,
    clean_path: &str,
    user_agent: Option<&str>,
    proto: &str,
    mgr: &Arc<JailbreakHostManager>,
    for_ps5_installer: bool,
) -> std::io::Result<()>
where
    S: AsyncReadExt + AsyncWriteExt + Unpin,
{
    let elnino_dir = mgr.elnino_dir();
    let elnino_version = fs::read_to_string(mgr.elnino_manifest_path())
        .ok()
        .and_then(|s| serde_json::from_str::<RepoBundleManifest>(&s).ok())
        .map(|m| m.version)
        .unwrap_or_else(|| "local".to_string());

    let head_only = method.eq_ignore_ascii_case("HEAD");
    let force_fw = raw_path
        .split_once('?')
        .map(|(_, q)| q.split('&').any(|kv| kv == "force=1"))
        .unwrap_or(false);

    let (status_line, content_type, body, allow_cache): (
        &'static str,
        &'static str,
        Vec<u8>,
        bool,
    ) = if for_ps5_installer {
        match clean_path {
            "/pspf-offline/bundle.json" => {
                match build_offline_bundle_manifest(&elnino_dir, &elnino_version)
                    .and_then(|b| serde_json::to_vec_pretty(&b).map_err(|e| e.to_string()))
                {
                    Ok(bytes) => ("HTTP/1.1 200 OK", "application/json; charset=utf-8", bytes, false),
                    Err(e) => (
                        "HTTP/1.1 503 Service Unavailable",
                        "application/json; charset=utf-8",
                        serde_json::json!({ "error": e }).to_string().into_bytes(),
                        false,
                    ),
                }
            }
            "/pspf-offline/cache.appcache" => match collect_elnino_files(&elnino_dir) {
                Ok(entries) => {
                    let manifest = build_appcache_manifest(&entries, &elnino_version, "");
                    (
                        "HTTP/1.1 200 OK",
                        "text/cache-manifest; charset=utf-8",
                        manifest.into_bytes(),
                        false,
                    )
                }
                Err(e) => (
                    "HTTP/1.1 503 Service Unavailable",
                    "text/plain; charset=utf-8",
                    e.into_bytes(),
                    false,
                ),
            },
            "/pspf-offline/installer.html" => match collect_elnino_files(&elnino_dir) {
                Ok(entries) => {
                    let www_count = entries.iter().filter(|e| e.kind == "www").count();
                    let html = render_installer_progress_html(
                        &elnino_version,
                        www_count,
                        "/cache.appcache",
                        "/app/index.html",
                        "/app/complete.json",
                        true,
                        None,
                    );
                    ("HTTP/1.1 200 OK", "text/html; charset=utf-8", html.into_bytes(), false)
                }
                Err(e) => (
                    "HTTP/1.1 503 Service Unavailable",
                    "text/plain; charset=utf-8",
                    e.into_bytes(),
                    false,
                ),
            },
            "/pspf-offline/pointer.html" => match collect_elnino_files(&elnino_dir) {
                Ok(entries) => {
                    let www_count = entries.iter().filter(|e| e.kind == "www").count();
                    let pldmgr_uri = detect_payload_manager_filename(&entries)
                        .map(|name| format!("file:{ELNINO_LOCAL_PAYLOADS_DIR}/{name}"));
                    let html = render_pointer_landing_html(
                        &elnino_version,
                        www_count,
                        "/cache.appcache",
                        "../elnino/index.html",
                        pldmgr_uri.as_deref(),
                    );
                    ("HTTP/1.1 200 OK", "text/html; charset=utf-8", html.into_bytes(), false)
                }
                Err(e) => (
                    "HTTP/1.1 503 Service Unavailable",
                    "text/plain; charset=utf-8",
                    e.into_bytes(),
                    false,
                ),
            },
            "/pspf-offline/complete.json" => match collect_elnino_files(&elnino_dir) {
                Ok(entries) => {
                    let www_count = entries.iter().filter(|e| e.kind == "www").count();
                    let json = build_complete_sentinel_json(&elnino_version, www_count);
                    (
                        "HTTP/1.1 200 OK",
                        "application/json; charset=utf-8",
                        json.into_bytes(),
                        false,
                    )
                }
                Err(e) => (
                    "HTTP/1.1 503 Service Unavailable",
                    "text/plain; charset=utf-8",
                    e.into_bytes(),
                    false,
                ),
            },
            "/pspf-offline/icon0.png" => (
                "HTTP/1.1 200 OK",
                "image/png",
                ELNINO_TILE_ICON_PNG.to_vec(),
                true,
            ),
            "/pspf-offline/icon0.svg" => (
                "HTTP/1.1 200 OK",
                "image/svg+xml; charset=utf-8",
                ELNINO_TILE_ICON_SVG.as_bytes().to_vec(),
                true,
            ),
            p if p.starts_with("/pspf-offline/files/") => {
                let rel_raw = &p["/pspf-offline/files/".len()..];
                serve_transformed_elnino_file(
                    &elnino_dir,
                    rel_raw,
                    Some("/cache.appcache"),
                    Some(ELNINO_LOCAL_PAYLOADS_DIR),
                )
            }
            _ => (
                "HTTP/1.1 404 Not Found",
                "text/plain; charset=utf-8",
                b"Not Found".to_vec(),
                false,
            ),
        }
    } else {
        match clean_path {
            "/offline" | "/offline/" | "/offline/index.html" => {
                match collect_elnino_files(&elnino_dir) {
                    Ok(entries) => {
                        let www_count = entries.iter().filter(|e| e.kind == "www").count();
                        let blocked_fw = if force_fw {
                            None
                        } else {
                            user_agent
                                .and_then(parse_ps5_fw_from_ua)
                                .filter(|(code, _)| !is_ps5_fw_supported(*code))
                                .map(|(_, label)| label)
                        };
                        let html = render_installer_progress_html(
                            &elnino_version,
                            www_count,
                            "/offline/cache.appcache",
                            "/offline/app/index.html",
                            "/offline/app/complete.json",
                            false,
                            blocked_fw.as_deref(),
                        );
                        (
                            "HTTP/1.1 200 OK",
                            "text/html; charset=utf-8",
                            html.into_bytes(),
                            blocked_fw.is_none(),
                        )
                    }
                    Err(e) => (
                        "HTTP/1.1 503 Service Unavailable",
                        "text/plain; charset=utf-8",
                        e.into_bytes(),
                        false,
                    ),
                }
            }
            "/offline/cache.appcache" => match collect_elnino_files(&elnino_dir) {
                Ok(entries) => {
                    let manifest = build_appcache_manifest(&entries, &elnino_version, "/offline");
                    (
                        "HTTP/1.1 200 OK",
                        "text/cache-manifest; charset=utf-8",
                        manifest.into_bytes(),
                        false,
                    )
                }
                Err(e) => (
                    "HTTP/1.1 503 Service Unavailable",
                    "text/plain; charset=utf-8",
                    e.into_bytes(),
                    false,
                ),
            },
            "/offline/app" | "/offline/app/" | "/offline/app/index.html" => {
                match collect_elnino_files(&elnino_dir) {
                    Ok(entries) => {
                        let www_count = entries.iter().filter(|e| e.kind == "www").count();
                        let html = render_pointer_landing_html(
                            &elnino_version,
                            www_count,
                            "/offline/cache.appcache",
                            "../elnino/index.html",
                            None,
                        );
                        ("HTTP/1.1 200 OK", "text/html; charset=utf-8", html.into_bytes(), true)
                    }
                    Err(e) => (
                        "HTTP/1.1 503 Service Unavailable",
                        "text/plain; charset=utf-8",
                        e.into_bytes(),
                        false,
                    ),
                }
            }
            "/offline/app/complete.json" => match collect_elnino_files(&elnino_dir) {
                Ok(entries) => {
                    let www_count = entries.iter().filter(|e| e.kind == "www").count();
                    let json = build_complete_sentinel_json(&elnino_version, www_count);
                    (
                        "HTTP/1.1 200 OK",
                        "application/json; charset=utf-8",
                        json.into_bytes(),
                        true,
                    )
                }
                Err(e) => (
                    "HTTP/1.1 503 Service Unavailable",
                    "text/plain; charset=utf-8",
                    e.into_bytes(),
                    false,
                ),
            },
            "/offline/elnino" | "/offline/elnino/" => serve_transformed_elnino_file(
                &elnino_dir,
                "index.html",
                Some("/offline/cache.appcache"),
                None,
            ),
            p if p.starts_with("/offline/elnino/") => {
                let rel_raw = &p["/offline/elnino/".len()..];
                serve_transformed_elnino_file(
                    &elnino_dir,
                    rel_raw,
                    Some("/offline/cache.appcache"),
                    None,
                )
            }
            _ => (
                "HTTP/1.1 404 Not Found",
                "text/plain; charset=utf-8",
                b"Not Found".to_vec(),
                false,
            ),
        }
    };

    write_http_response_with_cache(
        &mut stream,
        status_line,
        content_type,
        &body,
        head_only,
        allow_cache,
    )
    .await?;
    mgr.push_log(format!("[{proto}] {method} {raw_path} -> {status_line}"))
        .await;
    Ok(())
}

fn serve_transformed_elnino_file(
    elnino_dir: &Path,
    rel_raw: &str,
    manifest_href: Option<&str>,
    local_payload_dir: Option<&str>,
) -> (&'static str, &'static str, Vec<u8>, bool) {
    let Some(rel) = sanitize_relative_path(rel_raw) else {
        return (
            "HTTP/1.1 400 Bad Request",
            "text/plain; charset=utf-8",
            b"Invalid path".to_vec(),
            false,
        );
    };
    let full = elnino_dir.join(&rel);
    let Ok(bytes) = fs::read(&full) else {
        return (
            "HTTP/1.1 404 Not Found",
            "text/plain; charset=utf-8",
            b"Not Found".to_vec(),
            false,
        );
    };

    if rel == "index.html" {
        let raw = String::from_utf8_lossy(&bytes);
        let transformed = transform_elnino_index_html(&raw, manifest_href, true);
        return (
            "HTTP/1.1 200 OK",
            "text/html; charset=utf-8",
            transformed.into_bytes(),
            true,
        );
    }
    if rel == "src/main.js" {
        let raw = String::from_utf8_lossy(&bytes);
        let transformed = transform_elnino_main_js(&raw, local_payload_dir);
        return (
            "HTTP/1.1 200 OK",
            "application/javascript; charset=utf-8",
            transformed.into_bytes(),
            true,
        );
    }

    ("HTTP/1.1 200 OK", mime_for_path(&full), bytes, true)
}

fn format_bind_error(proto: &str, port: u16, err: std::io::Error) -> String {
    if err.kind() == std::io::ErrorKind::PermissionDenied && port < 1024 {
        format!(
            "Permission denied binding {proto} port {port}. On macOS/Linux, ports below 1024 require elevated privileges (or use unprivileged ports 1053 / 8080 / 8443)."
        )
    } else {
        format!("Failed binding {proto} port {port}: {err}")
    }
}

async fn enable_macos_pfctl_redirect(
    lan_ip: &str,
    dns_ext: u16,
    dns_int: u16,
    http_ext: u16,
    http_int: u16,
    https_ext: u16,
    https_int: u16,
) -> Result<(), String> {
    let parsed_ip: Ipv4Addr = lan_ip
        .parse()
        .map_err(|_| format!("Invalid IPv4 address for pfctl redirect: {lan_ip}"))?;
    let rules = format!(
        "rdr pass inet proto udp from any to {parsed_ip} port {dns_ext} -> {parsed_ip} port {dns_int}\n\
         rdr pass inet proto tcp from any to {parsed_ip} port {http_ext} -> {parsed_ip} port {http_int}\n\
         rdr pass inet proto tcp from any to {parsed_ip} port {https_ext} -> {parsed_ip} port {https_int}\n"
    );
    let escaped_rules = rules.replace('\n', "\\n");
    let shell_cmd = format!(
        "printf '{escaped_rules}' | pfctl -a com.apple/pspackforge-jb-host -f - && pfctl -E || true"
    );
    let apple_script = format!(
        "do shell script \"{}\" with administrator privileges",
        shell_cmd.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let output = tokio::process::Command::new("osascript")
        .args(["-e", &apple_script])
        .output()
        .await
        .map_err(|e| format!("Failed invoking macOS elevation prompt: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Administrator permission cancelled. Switch to ports 1053 / 8080 / 8443 or grant permission.".to_string()
        } else {
            format!("Elevation failed: {stderr}")
        });
    }
    Ok(())
}

async fn disable_macos_pfctl_redirect() {
    if cfg!(target_os = "macos") {
        let _ = tokio::process::Command::new("osascript")
            .args([
                "-e",
                "do shell script \"pfctl -a com.apple/pspackforge-jb-host -F all\" with administrator privileges",
            ])
            .output()
            .await;
    }
}
