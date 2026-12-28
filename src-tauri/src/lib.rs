// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::path::PathBuf;
use std::sync::Arc;

use pspackforge_jb_host::config::{default_data_dir, HostConfig, HostMode};
use pspackforge_jb_host::host::{
    JailbreakHostManager, JailbreakHostStatus, ProvisionPs5Options, ProvisionPs5Result,
};
use pspackforge_jb_host::{
    APP_NAME, APP_VERSION, BUILD_DATE, BUILD_HASH, COMPANY_URL, COPYRIGHT_NOTICE, HOMEPAGE_URL,
    LICENSE_SUMMARY,
};
use serde::Serialize;
use tauri::{Manager, State};

pub struct AppState {
    pub host: Arc<JailbreakHostManager>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppMeta {
    pub app_name: String,
    pub version: String,
    pub build_hash: String,
    pub build_date: String,
    pub homepage_url: String,
    pub company_url: String,
    pub payloads_url: String,
    pub copyright_notice: String,
    pub license_summary: String,
}

#[tauri::command]
fn jb_app_meta() -> AppMeta {
    AppMeta {
        app_name: APP_NAME.to_string(),
        version: APP_VERSION.to_string(),
        build_hash: BUILD_HASH.to_string(),
        build_date: BUILD_DATE.to_string(),
        homepage_url: HOMEPAGE_URL.to_string(),
        company_url: COMPANY_URL.to_string(),
        payloads_url: "https://payloads.pspackforge.com".to_string(),
        copyright_notice: COPYRIGHT_NOTICE.to_string(),
        license_summary: LICENSE_SUMMARY.to_string(),
    }
}

#[tauri::command]
async fn jb_status(state: State<'_, AppState>) -> Result<JailbreakHostStatus, String> {
    Ok(state.host.status().await)
}

#[tauri::command]
async fn jb_set_config(
    state: State<'_, AppState>,
    config: HostConfig,
) -> Result<JailbreakHostStatus, String> {
    state.host.set_config(config).await
}

#[tauri::command]
async fn jb_sync_mode(
    state: State<'_, AppState>,
    mode: HostMode,
) -> Result<JailbreakHostStatus, String> {
    state.host.sync_mode(mode).await
}

#[tauri::command]
async fn jb_clear_assets(
    state: State<'_, AppState>,
    mode: HostMode,
) -> Result<JailbreakHostStatus, String> {
    state.host.clear_synced_assets(mode).await
}

#[tauri::command]
async fn jb_probe_ps5(
    state: State<'_, AppState>,
    host: Option<String>,
    port: Option<u16>,
) -> Result<JailbreakHostStatus, String> {
    Ok(state.host.probe_ps5(host, port).await)
}

#[tauri::command]
async fn jb_reboot_ps5(
    state: State<'_, AppState>,
    host: Option<String>,
) -> Result<String, String> {
    state.host.reboot_ps5(host).await
}

#[tauri::command]
async fn jb_provision_ps5(
    state: State<'_, AppState>,
    options: ProvisionPs5Options,
) -> Result<ProvisionPs5Result, String> {
    state.host.provision_ps5(options).await
}

#[tauri::command]
async fn jb_open_log_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("jailbreak-log") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(
        &app,
        "jailbreak-log",
        tauri::WebviewUrl::App("index.html?window=jailbreak-log".into()),
    )
    .title("PSPackForge Jailbreak Host — Server Activity Log")
    .inner_size(820.0, 520.0)
    .min_inner_size(480.0, 320.0)
    .resizable(true)
    .build()
    .map_err(|e| format!("Failed creating Server Activity Log window: {e}"))?;
    Ok(())
}

#[tauri::command]
async fn jb_start(
    state: State<'_, AppState>,
    dns_port: u16,
    http_port: u16,
    https_port: u16,
    lan_ip: Option<String>,
    www_dir: Option<String>,
) -> Result<JailbreakHostStatus, String> {
    let custom_dir = www_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    state
        .host
        .start(dns_port, http_port, https_port, lan_ip, custom_dir)
        .await
}

#[tauri::command]
async fn jb_stop(state: State<'_, AppState>) -> Result<JailbreakHostStatus, String> {
    Ok(state.host.stop().await)
}

#[tauri::command]
async fn jb_clear_logs(state: State<'_, AppState>) -> Result<JailbreakHostStatus, String> {
    state.host.clear_logs().await;
    Ok(state.host.status().await)
}

#[tauri::command]
async fn jb_send_nanodns(
    state: State<'_, AppState>,
    send_mode: String,
    host: String,
    port: u16,
) -> Result<String, String> {
    state.host.send_nanodns_elf(&send_mode, &host, port).await
}

#[tauri::command]
async fn jb_send_zftpd(
    state: State<'_, AppState>,
    send_mode: String,
    host: String,
    port: u16,
) -> Result<String, String> {
    state.host.send_zftpd_elf(&send_mode, &host, port).await
}

#[tauri::command]
async fn jb_send_installer(
    state: State<'_, AppState>,
    send_mode: String,
    host: String,
    port: u16,
) -> Result<String, String> {
    state.host.send_installer_elf(&send_mode, &host, port).await
}

#[tauri::command]
async fn jb_send_webkitty_bin(
    state: State<'_, AppState>,
    payload_key: String,
    host: String,
    port: u16,
) -> Result<String, String> {
    state
        .host
        .send_webkitty_bin(&payload_key, &host, port)
        .await
}

#[tauri::command]
async fn jb_send_ps4_helper(
    state: State<'_, AppState>,
    host: String,
    port: u16,
) -> Result<String, String> {
    state.host.send_ps4_helper_elf(&host, port).await
}

#[tauri::command]
async fn jb_send_ps5_helper(
    state: State<'_, AppState>,
    send_mode: String,
    host: String,
    port: u16,
) -> Result<String, String> {
    state.host.send_ps5_helper_elf(&send_mode, &host, port).await
}

#[tauri::command]
async fn jb_send_elnino_installer(
    state: State<'_, AppState>,
    send_mode: String,
    host: String,
    port: u16,
) -> Result<String, String> {
    state
        .host
        .send_elnino_offline_installer_elf(&send_mode, &host, port)
        .await
}

#[tauri::command]
async fn jb_send_custom_payload(
    state: State<'_, AppState>,
    send_mode: String,
    host: String,
    port: u16,
    file_path: String,
) -> Result<String, String> {
    state
        .host
        .send_custom_payload(&send_mode, &host, port, &PathBuf::from(file_path))
        .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let host = Arc::new(JailbreakHostManager::new(default_data_dir()));
    let shutdown_host = Arc::clone(&host);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState { host })
        .invoke_handler(tauri::generate_handler![
            jb_app_meta,
            jb_status,
            jb_set_config,
            jb_sync_mode,
            jb_clear_assets,
            jb_probe_ps5,
            jb_reboot_ps5,
            jb_provision_ps5,
            jb_open_log_window,
            jb_start,
            jb_stop,
            jb_clear_logs,
            jb_send_nanodns,
            jb_send_zftpd,
            jb_send_installer,
            jb_send_elnino_installer,
            jb_send_ps4_helper,
            jb_send_ps5_helper,
            jb_send_webkitty_bin,
            jb_send_custom_payload,
        ])
        .on_window_event(move |window, event| {
            if window.label() == "main" {
                if let tauri::WindowEvent::Destroyed = event {
                    let mgr = Arc::clone(&shutdown_host);
                    tauri::async_runtime::spawn(async move {
                        let _ = mgr.stop().await;
                    });
                }
            }
        })
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title(&format!("{APP_NAME} v{APP_VERSION} · Enyutech LLC"));
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running PSPackForge Jailbreak Host");
}
