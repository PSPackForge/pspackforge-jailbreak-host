// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

import { invoke } from "@tauri-apps/api/core";

export type HostMode = "autoloader" | "elnino" | "webkitty";

export interface HostConfig {
  hostMode: HostMode;
  consoleIp: string;
  autoPushPayloadManager: boolean;
  autoPushZftpd: boolean;
}

export interface JailbreakHostStatus {
  running: boolean;
  lanIp: string;
  dnsPort: number;
  httpPort: number;
  httpsPort: number;
  wwwDir: string;
  wwwFileCount: number;
  version: string | null;
  elninoDir: string;
  elninoFileCount: number;
  elninoVersion: string | null;
  elninoSupportedFirmwares: string[];
  webkittyDir: string;
  webkittyFileCount: number;
  webkittyVersion: string | null;
  config: HostConfig;
  logs: string[];
}

export interface AppMeta {
  appName: string;
  version: string;
  buildHash: string;
  buildDate: string;
  homepageUrl: string;
  companyUrl: string;
  payloadsUrl: string;
  copyrightNotice: string;
  licenseSummary: string;
}

export const isTauri = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const getAppMeta = () => invoke<AppMeta>("jb_app_meta");
export const getStatus = () => invoke<JailbreakHostStatus>("jb_status");
export const setConfig = (config: HostConfig) =>
  invoke<JailbreakHostStatus>("jb_set_config", { config });
export const syncMode = (mode: HostMode) =>
  invoke<JailbreakHostStatus>("jb_sync_mode", { mode });
export const startHost = (params: {
  dnsPort: number;
  httpPort: number;
  httpsPort: number;
  lanIp?: string | null;
  wwwDir?: string | null;
}) => invoke<JailbreakHostStatus>("jb_start", params);
export const stopHost = () => invoke<JailbreakHostStatus>("jb_stop");
export const clearLogs = () => invoke<JailbreakHostStatus>("jb_clear_logs");
export const sendNanoDns = (sendMode: string, host: string, port: number) =>
  invoke<string>("jb_send_nanodns", { sendMode, host, port });
export const sendZftpd = (sendMode: string, host: string, port: number) =>
  invoke<string>("jb_send_zftpd", { sendMode, host, port });
export const sendInstaller = (sendMode: string, host: string, port: number) =>
  invoke<string>("jb_send_installer", { sendMode, host, port });
export const sendElNinoInstaller = (sendMode: string, host: string, port: number) =>
  invoke<string>("jb_send_elnino_installer", { sendMode, host, port });
export const sendPs4Helper = (host: string, port: number) =>
  invoke<string>("jb_send_ps4_helper", { host, port });
export const sendPs5Helper = (sendMode: string, host: string, port: number) =>
  invoke<string>("jb_send_ps5_helper", { sendMode, host, port });
export const sendWebkittyBin = (payloadKey: string, host: string, port: number) =>
  invoke<string>("jb_send_webkitty_bin", { payloadKey, host, port });
export const sendCustomPayload = (
  sendMode: string,
  host: string,
  port: number,
  filePath: string
) => invoke<string>("jb_send_custom_payload", { sendMode, host, port, filePath });
