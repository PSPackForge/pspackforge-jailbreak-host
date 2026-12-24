// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HostMode {
    #[default]
    Autoloader,
    Elnino,
    Webkitty,
}

impl HostMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Autoloader => "autoloader",
            Self::Elnino => "elnino",
            Self::Webkitty => "webkitty",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Autoloader => "WebKit Autoloader (PS5 3.00–13.60)",
            Self::Elnino => "ElNino (PS5 14.00–14.42+)",
            Self::Webkitty => "WebKitty (PS4 4.50–14.04)",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "autoloader" | "webkit" | "ps5-webkit-autoloader" => Some(Self::Autoloader),
            "elnino" => Some(Self::Elnino),
            "webkitty" | "ps4" => Some(Self::Webkitty),
            _ => None,
        }
    }
}

impl fmt::Display for HostMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostConfig {
    #[serde(default)]
    pub host_mode: HostMode,
    #[serde(default)]
    pub console_ip: String,
    #[serde(default = "default_true")]
    pub auto_push_payload_manager: bool,
    #[serde(default = "default_true")]
    pub auto_push_zftpd: bool,
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            host_mode: HostMode::Autoloader,
            console_ip: String::new(),
            auto_push_payload_manager: true,
            auto_push_zftpd: true,
        }
    }
}

/// Resolves the default persistent data directory without third-party directory crates.
pub fn default_data_dir() -> PathBuf {
    if let Some(custom) = std::env::var_os("PSPF_JB_DATA_DIR") {
        let p = PathBuf::from(custom);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("pspackforge-jb-host");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("pspackforge-jb-host");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("pspackforge-jb-host");
            }
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("pspackforge-jb-host");
        }
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(".pspackforge-jb-host")
}
