/* SPDX-License-Identifier: GPL-3.0-or-later */
/*
 * PSPackForge ElNino Offline Installer — Clean-Room PS5 Payload Core
 * Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.
 *
 * Separate standalone PS5 payload subproject licensed under GPL-3.0-or-later
 * to comply with ps5-payload-dev/sdk (GPL-3.0 CRT).
 *
 * Exploit Chain Attribution:
 *   This payload bundles ZERO exploit code. It runtime-fetches the user's
 *   synced copy of ElNino by BreadJS, Ascend & GK1899
 *   (https://github.com/BreadJS/elnino, GPL-3.0) from PSPackForge Jailbreak
 *   Host over LAN, caches it into PS5 WebKit AppCache on 127.0.0.1:18183, and
 *   registers the offline Media-tab app tile (PSPF00014).
 */

#ifndef PSPF_ELNINO_INSTALLER_CORE_H
#define PSPF_ELNINO_INSTALLER_CORE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define PSPF_ELNINO_INSTALLER_VERSION "0.2.0"
#define PSPF_ELNINO_TITLE_ID "PSPF00014"
#define PSPF_ELNINO_APP_TITLE "ElNino Offline"
#define PSPF_ELNINO_LOOPBACK_PORT 18183
#define PSPF_ELNINO_FW_MIN 1400u
#define PSPF_ELNINO_FW_MAX 1442u
#define PSPF_ELNINO_HOST_SLOT_LEN 256
#define PSPF_ELNINO_MAX_FILES 256
#define PSPF_ELNINO_MAX_PATH 512

typedef struct {
  char host[128];
  uint16_t port;
  char base_path[192];
} pf_http_url_t;

typedef struct {
  char path[256];
  bool is_payload;
} pf_bundle_file_t;

typedef struct {
  char title_id[16];
  char app_title[64];
  char elnino_version[64];
  uint16_t loopback_port;
  size_t file_count;
  pf_bundle_file_t files[PSPF_ELNINO_MAX_FILES];
} pf_bundle_manifest_t;

/* Patched in-memory by PSPackForge Jailbreak Host right before sending ELF. */
extern char g_pspf_elnino_host_cfg[PSPF_ELNINO_HOST_SLOT_LEN];

const char *pf_elnino_get_host_url(char *out, size_t out_cap,
                                   const char *fallback_source_file);
bool pf_elnino_parse_http_url(const char *url, pf_http_url_t *out);
bool pf_elnino_safe_relpath(const char *rel);
bool pf_elnino_parse_bundle_json(const char *json, pf_bundle_manifest_t *out);
int pf_elnino_build_param_json(const char *title_id, const char *app_title,
                               uint16_t loopback_port, const char *version,
                               char *out, size_t out_cap);
const char *pf_elnino_mime_for_path(const char *path);
int pf_elnino_mkdir_p(const char *dir_path);
int pf_elnino_ensure_parent_dirs(const char *file_path);

/* HTTP header & PS5 firmware range gating (14.00–14.42). */
bool pf_elnino_extract_http_header(const char *http_req,
                                   const char *header_name, char *out,
                                   size_t out_cap);
bool pf_elnino_parse_ps5_fw(const char *user_agent, uint16_t *out_code,
                            char *out_label, size_t label_cap);
bool pf_elnino_is_fw_supported(uint16_t fw_code);
int pf_elnino_gate_installer_html(const char *raw_html, const char *blocked_fw,
                                  char *out, size_t out_cap);

/* Targeted WebKit AppCache SQLite cleanup for error recovery. */
int pf_elnino_clear_webkit_appcache_dir(const char *user_home_dir);

/* Persistent timestamped diagnostic log (/data/pspackforge_elnino/install.log). */
int pf_elnino_log_open(const char *log_path);
void pf_elnino_logf(const char *fmt, ...)
    __attribute__((format(printf, 1, 2)));
void pf_elnino_log_close(void);

int pf_elnino_http_get_to_buf(const pf_http_url_t *base, const char *sub_path,
                              char **out_buf, size_t *out_len,
                              size_t max_bytes);
int pf_elnino_http_get_to_file(const pf_http_url_t *base, const char *sub_path,
                               const char *dst_path);

#endif /* PSPF_ELNINO_INSTALLER_CORE_H */
