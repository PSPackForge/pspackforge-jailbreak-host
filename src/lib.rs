// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

//! Standalone clean-room DNS + HTTP/HTTPS User's Guide Jailbreak Host
//! extracted from PSPackForge (<https://pspackforge.com>).

pub mod assets;
pub mod config;
pub mod dns;
pub mod elnino_offline;
pub mod host;
pub mod http;
pub mod payloads;

pub const APP_NAME: &str = "PSPackForge Jailbreak Host";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_HASH: &str = env!("PSPF_JB_BUILD_HASH");
pub const BUILD_DATE: &str = env!("PSPF_JB_BUILD_DATE");
pub const APP_USER_AGENT: &str = concat!("PSPackForge-Jailbreak-Host/", env!("CARGO_PKG_VERSION"));
pub const SERVER_HEADER: &str = concat!("PSPackForge-Jailbreak-Host/", env!("CARGO_PKG_VERSION"));
pub const HOMEPAGE_URL: &str = "https://pspackforge.com";
pub const COMPANY_URL: &str = "https://enyutech.com";
pub const COPYRIGHT_NOTICE: &str =
    "Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez. All rights reserved.";
pub const LICENSE_SUMMARY: &str =
    "Source-Available under PolyForm Noncommercial License 1.0.0 (noncommercial use only; see LICENSE & NOTICE).";

pub fn version_banner() -> String {
    format!(
        "{APP_NAME} v{APP_VERSION} ({BUILD_HASH}, {BUILD_DATE})\n\
         {COPYRIGHT_NOTICE}\n\
         {LICENSE_SUMMARY}\n\
         Project: {HOMEPAGE_URL} · Publisher: {COMPANY_URL}"
    )
}
