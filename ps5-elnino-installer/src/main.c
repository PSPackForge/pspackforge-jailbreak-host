/* SPDX-License-Identifier: GPL-3.0-or-later */
/*
 * PSPackForge ElNino Offline Installer — Clean-Room PS5 ELF Entry Point
 * Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.
 *
 * Separate standalone PS5 payload subproject licensed under GPL-3.0-or-later
 * to comply with ps5-payload-dev/sdk (GPL-3.0 CRT).
 *
 * Exploit Chain Attribution:
 *   ElNino by BreadJS, Ascend & GK1899 (https://github.com/BreadJS/elnino, GPL-3.0).
 *   This installer bundles zero exploit code; it syncs the user's ElNino copy
 *   from PSPackForge Jailbreak Host, caches it via PS5 WebKit AppCache on
 *   127.0.0.1:18183 with a stable pointer landing page and completeness
 *   sentinel, and registers the offline Media-tab tile (PSPF00014).
 */

#define _POSIX_C_SOURCE 200809L

#include "installer_core.h"

#include <arpa/inet.h>
#include <dirent.h>
#include <errno.h>
#include <netinet/in.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

#ifdef __PROSPERO__
typedef struct {
  char reserved[45];
  char message[3075];
} pf_notify_req_t;

#define PF_SYSMODULE_INTERNAL_USER_SERVICE 0x80000011u
#define PF_SYSMODULE_INTERNAL_APPINSTUTIL 0x80000014u

int sceKernelSendNotificationRequest(int device, pf_notify_req_t *req,
                                     size_t size, int blocking);
int sceSysmoduleLoadModuleInternal(uint32_t module_id);
int sceUserServiceInitialize(const void *init_params);
int sceUserServiceTerminate(void);
int sceUserServiceGetForegroundUser(int *user_id);
int sceAppInstUtilInitialize(void);
int sceAppInstUtilTerminate(void);
int sceAppInstUtilAppExists(const char *title_id, int *exists);
int sceAppInstUtilAppUnInstall(const char *title_id);
int sceAppInstUtilAppInstallTitleDir(const char *title_id, const char *path,
                                     void *reserved);
int sceAppInstUtilAppInstallAll(void *reserved);
int sceSystemServiceLaunchWebBrowser(const char *uri, void *param);
#endif

static const char *kBaseDataDir = "/data/pspackforge_elnino";
#ifdef __PROSPERO__
static const char *kLogPath = "/data/pspackforge_elnino/install.log";
#else
static const char *kLogPath = "/tmp/pspf_elnino_host_install.log";
#endif
static const char *kSourceTxtPath = "/data/pspackforge_elnino/source.txt";
static const char *kWwwDir = "/data/pspackforge_elnino/www";
static const char *kPayloadsDir = "/data/pspackforge_elnino/payloads";
static const char *kInstallerHtmlPath = "/data/pspackforge_elnino/installer.html";
static const char *kPointerHtmlPath = "/data/pspackforge_elnino/pointer.html";
static const char *kCompleteJsonPath = "/data/pspackforge_elnino/complete.json";
static const char *kAppCachePath = "/data/pspackforge_elnino/cache.appcache";

static volatile int g_install_done = 0;
static volatile int g_pending_reopen = 0;

static void notify_ps5(const char *msg) {
  pf_elnino_logf("NOTIFY: %s", msg);
#ifdef __PROSPERO__
  pf_notify_req_t req;
  memset(&req, 0, sizeof(req));
  snprintf(req.message, sizeof(req.message), "%s", msg);
  sceKernelSendNotificationRequest(0, &req, sizeof(req), 0);
#endif
}

static bool file_exists_nonempty(const char *path) {
  struct stat st;
  return (stat(path, &st) == 0 && S_ISREG(st.st_mode) && st.st_size > 0);
}

static int copy_file(const char *src, const char *dst) {
  if (pf_elnino_ensure_parent_dirs(dst) != 0) {
    return -1;
  }
  FILE *in = fopen(src, "rb");
  if (in == NULL) {
    return -1;
  }
  FILE *out = fopen(dst, "wb");
  if (out == NULL) {
    fclose(in);
    return -1;
  }
  char buf[16384];
  size_t n = 0;
  int ok = 0;
  while ((n = fread(buf, 1, sizeof(buf), in)) > 0) {
    if (fwrite(buf, 1, n, out) != n) {
      ok = -1;
      break;
    }
  }
  fclose(in);
  fclose(out);
  return ok;
}

static int write_text_file(const char *dst, const char *text, size_t len) {
  if (pf_elnino_ensure_parent_dirs(dst) != 0) {
    return -1;
  }
  FILE *fp = fopen(dst, "wb");
  if (fp == NULL) {
    return -1;
  }
  size_t written = fwrite(text, 1, len, fp);
  fclose(fp);
  return written == len ? 0 : -1;
}

static int stage_media_tile_metadata(const pf_bundle_manifest_t *manifest,
                                     const char *staged_icon_path) {
  char param_path[PSPF_ELNINO_MAX_PATH];
  char meta_param_path[PSPF_ELNINO_MAX_PATH];
  char app_icon_path[PSPF_ELNINO_MAX_PATH];
  char meta_icon_path[PSPF_ELNINO_MAX_PATH];
  char param_json[2048];

  snprintf(param_path, sizeof(param_path), "/user/app/%s/sce_sys/param.json",
           manifest->title_id);
  snprintf(meta_param_path, sizeof(meta_param_path),
           "/user/appmeta/%s/param.json", manifest->title_id);
  snprintf(app_icon_path, sizeof(app_icon_path),
           "/user/app/%s/sce_sys/icon0.png", manifest->title_id);
  snprintf(meta_icon_path, sizeof(meta_icon_path),
           "/user/appmeta/%s/icon0.png", manifest->title_id);

  int plen = pf_elnino_build_param_json(
      manifest->title_id, manifest->app_title, manifest->loopback_port,
      manifest->elnino_version, param_json, sizeof(param_json));
  if (plen <= 0) {
    pf_elnino_logf("ERROR: pf_elnino_build_param_json failed");
    return -1;
  }

  if (write_text_file(param_path, param_json, (size_t)plen) != 0) {
    pf_elnino_logf("ERROR: failed writing %s (errno=%d)", param_path, errno);
    return -1;
  }
  pf_elnino_logf("Staged %s (%d bytes)", param_path, plen);

  if (write_text_file(meta_param_path, param_json, (size_t)plen) == 0) {
    pf_elnino_logf("Mirrored %s", meta_param_path);
  } else {
    pf_elnino_logf("WARN: could not mirror %s (errno=%d)", meta_param_path,
                   errno);
  }

  if (staged_icon_path != NULL) {
    int rc_app = copy_file(staged_icon_path, app_icon_path);
    int rc_meta = copy_file(staged_icon_path, meta_icon_path);
    pf_elnino_logf("Staged icon0.png: app=%d meta=%d", rc_app, rc_meta);
  }
  return 0;
}

static int launch_ps5_browser_with_retry(const char *url) {
#ifdef __PROSPERO__
  int rc = sceSystemServiceLaunchWebBrowser(url, NULL);
  pf_elnino_logf("sceSystemServiceLaunchWebBrowser(%s) -> 0x%08x", url,
                 (unsigned int)rc);
  if (rc != 0) {
    sleep(1);
    rc = sceSystemServiceLaunchWebBrowser(url, NULL);
    pf_elnino_logf("sceSystemServiceLaunchWebBrowser retry(%s) -> 0x%08x", url,
                   (unsigned int)rc);
  }
  return rc;
#else
  pf_elnino_logf("Host dry-run: browser ready at %s", url);
  return 0;
#endif
}

static int clear_foreground_webkit_appcache(void) {
  int total_removed = 0;
#ifdef __PROSPERO__
  int uid = 0;
  int rc = sceUserServiceGetForegroundUser(&uid);
  pf_elnino_logf("sceUserServiceGetForegroundUser -> rc=0x%08x uid=0x%08x",
                 (unsigned int)rc, (unsigned int)uid);
  if (rc == 0 && uid != 0) {
    char home_dir[128];
    snprintf(home_dir, sizeof(home_dir), "/user/home/%08x", (unsigned int)uid);
    int removed = pf_elnino_clear_webkit_appcache_dir(home_dir);
    if (removed > 0) {
      total_removed += removed;
    }
  }
  /* Fallback scan across /user/home/<uid_hex> if foreground user had no DBs. */
  if (total_removed == 0) {
    DIR *d = opendir("/user/home");
    if (d != NULL) {
      struct dirent *ent = NULL;
      while ((ent = readdir(d)) != NULL) {
        if (ent->d_name[0] == '.') {
          continue;
        }
        char home_dir[256];
        snprintf(home_dir, sizeof(home_dir), "/user/home/%s", ent->d_name);
        int removed = pf_elnino_clear_webkit_appcache_dir(home_dir);
        if (removed > 0) {
          total_removed += removed;
        }
      }
      closedir(d);
    }
  }
#else
  pf_elnino_logf("Host dry-run: simulated WebKit AppCache clear");
#endif
  pf_elnino_logf("WebKit AppCache repair removed %d file(s)", total_removed);
  return total_removed;
}

static int register_media_tile(const pf_bundle_manifest_t *manifest,
                               char *err_buf, size_t err_cap) {
#ifdef __PROSPERO__
  int mod_rc =
      sceSysmoduleLoadModuleInternal(PF_SYSMODULE_INTERNAL_APPINSTUTIL);
  pf_elnino_logf("sceSysmoduleLoadModuleInternal(APPINSTUTIL) -> 0x%08x",
                 (unsigned int)mod_rc);

  int init_rc = sceAppInstUtilInitialize();
  pf_elnino_logf("sceAppInstUtilInitialize -> 0x%08x", (unsigned int)init_rc);
  if (init_rc != 0) {
    snprintf(err_buf, err_cap, "sceAppInstUtilInitialize failed: 0x%08x",
             (unsigned int)init_rc);
    return -1;
  }

  int exists = 0;
  int exists_rc = sceAppInstUtilAppExists(manifest->title_id, &exists);
  pf_elnino_logf("sceAppInstUtilAppExists(%s) -> rc=0x%08x exists=%d",
                 manifest->title_id, (unsigned int)exists_rc, exists);
  if (exists_rc == 0 && exists != 0) {
    int un_rc = sceAppInstUtilAppUnInstall(manifest->title_id);
    pf_elnino_logf("sceAppInstUtilAppUnInstall(%s) -> 0x%08x",
                   manifest->title_id, (unsigned int)un_rc);
  }

  int rc = sceAppInstUtilAppInstallTitleDir(manifest->title_id, "/user/app/",
                                            NULL);
  pf_elnino_logf("sceAppInstUtilAppInstallTitleDir(%s) -> 0x%08x",
                 manifest->title_id, (unsigned int)rc);
  if (rc != 0 && (unsigned int)rc != 0x80990002u) {
    /* On PS5 12.00–14.42+, per-title install may decline; fall back to batch. */
    int batch_rc = sceAppInstUtilAppInstallAll(NULL);
    pf_elnino_logf("sceAppInstUtilAppInstallAll() -> 0x%08x",
                   (unsigned int)batch_rc);
    if (batch_rc != 0 && (unsigned int)batch_rc != 0x80990002u) {
      snprintf(err_buf, err_cap,
               "InstallTitleDir=0x%08x, InstallAll=0x%08x", (unsigned int)rc,
               (unsigned int)batch_rc);
      sceAppInstUtilTerminate();
      return -1;
    }
  }

  sceAppInstUtilTerminate();
  snprintf(err_buf, err_cap, "Registered %s (%s) in PS5 Media tab",
           manifest->title_id, manifest->app_title);
  pf_elnino_logf("SUCCESS: %s", err_buf);
  return 0;
#else
  snprintf(err_buf, err_cap,
           "Host dry-run: would register %s (%s) -> http://127.0.0.1:%u/app/index.html",
           manifest->title_id, manifest->app_title,
           (unsigned int)manifest->loopback_port);
  pf_elnino_logf("SUCCESS: %s", err_buf);
  return 0;
#endif
}

static void send_all(int fd, const char *buf, size_t len) {
  size_t sent = 0;
  while (sent < len) {
    ssize_t w = send(fd, buf + sent, len - sent, 0);
    if (w <= 0) {
      break;
    }
    sent += (size_t)w;
  }
}

static void send_simple_response(int fd, int code, const char *reason,
                                 const char *ctype, const char *body) {
  char hdr[512];
  size_t blen = strlen(body);
  int hlen = snprintf(hdr, sizeof(hdr),
                      "HTTP/1.1 %d %s\r\n"
                      "Content-Type: %s\r\n"
                      "Cache-Control: no-store\r\n"
                      "Content-Length: %zu\r\n"
                      "Connection: close\r\n\r\n",
                      code, reason, ctype, blen);
  if (hlen > 0) {
    send_all(fd, hdr, (size_t)hlen);
  }
  if (blen > 0) {
    send_all(fd, body, blen);
  }
}

static void serve_local_file(int fd, const char *file_path,
                             const char *override_mime, bool is_manifest) {
  FILE *fp = fopen(file_path, "rb");
  if (fp == NULL) {
    send_simple_response(fd, 404, "Not Found", "text/plain; charset=utf-8",
                         "Not Found");
    return;
  }
  struct stat st;
  if (fstat(fileno(fp), &st) != 0 || !S_ISREG(st.st_mode)) {
    fclose(fp);
    send_simple_response(fd, 404, "Not Found", "text/plain; charset=utf-8",
                         "Not Found");
    return;
  }

  const char *mime =
      override_mime != NULL ? override_mime : pf_elnino_mime_for_path(file_path);
  const char *cache_hdr = is_manifest ? "no-cache, must-revalidate"
                                      : "public, max-age=31536000";
  char hdr[512];
  int hlen = snprintf(hdr, sizeof(hdr),
                      "HTTP/1.1 200 OK\r\n"
                      "Server: PSPackForge-ElNino-Installer/" PSPF_ELNINO_INSTALLER_VERSION "\r\n"
                      "Content-Type: %s\r\n"
                      "Cache-Control: %s\r\n"
                      "Content-Length: %lld\r\n"
                      "Connection: close\r\n\r\n",
                      mime, cache_hdr, (long long)st.st_size);
  if (hlen > 0) {
    send_all(fd, hdr, (size_t)hlen);
  }
  char chunk[16384];
  size_t n = 0;
  while ((n = fread(chunk, 1, sizeof(chunk), fp)) > 0) {
    send_all(fd, chunk, n);
  }
  fclose(fp);
}

static void serve_gated_installer_index(int fd, const char *req,
                                        bool force_override) {
  char ua[256] = {0};
  (void)pf_elnino_extract_http_header(req, "User-Agent", ua, sizeof(ua));

  char blocked_fw[32] = {0};
  uint16_t fw_code = 0;
  char fw_label[32] = {0};
  bool has_ps5_fw =
      pf_elnino_parse_ps5_fw(ua, &fw_code, fw_label, sizeof(fw_label));

  if (!force_override) {
    if (has_ps5_fw && !pf_elnino_is_fw_supported(fw_code)) {
      snprintf(blocked_fw, sizeof(blocked_fw), "%s", fw_label);
      pf_elnino_logf("FW-GATE: withholding manifest for unsupported PS5/%s (UA=%s)",
                     blocked_fw, ua);
    } else if (has_ps5_fw) {
      pf_elnino_logf("FW-GATE: allowed supported PS5/%s", fw_label);
    }
  } else {
    pf_elnino_logf("FW-GATE: force=1 override requested (UA=%s)", ua);
  }

  if (blocked_fw[0] == '\0') {
    serve_local_file(fd, kInstallerHtmlPath, "text/html; charset=utf-8", false);
    return;
  }

  FILE *fp = fopen(kInstallerHtmlPath, "rb");
  if (fp == NULL) {
    send_simple_response(fd, 500, "Internal Server Error",
                         "text/plain; charset=utf-8",
                         "Missing installer.html");
    return;
  }
  struct stat st;
  if (fstat(fileno(fp), &st) != 0 || st.st_size <= 0 ||
      st.st_size > 256 * 1024) {
    fclose(fp);
    send_simple_response(fd, 500, "Internal Server Error",
                         "text/plain; charset=utf-8",
                         "Invalid installer.html");
    return;
  }
  size_t raw_len = (size_t)st.st_size;
  char *raw = (char *)malloc(raw_len + 1);
  char *gated = (char *)malloc(raw_len + 512);
  if (raw == NULL || gated == NULL) {
    free(raw);
    free(gated);
    fclose(fp);
    send_simple_response(fd, 500, "Internal Server Error",
                         "text/plain; charset=utf-8", "Out of memory");
    return;
  }
  size_t rd = fread(raw, 1, raw_len, fp);
  fclose(fp);
  raw[rd] = '\0';

  int glen =
      pf_elnino_gate_installer_html(raw, blocked_fw, gated, raw_len + 512);
  if (glen > 0) {
    send_simple_response(fd, 200, "OK", "text/html; charset=utf-8", gated);
  } else {
    send_simple_response(fd, 500, "Internal Server Error",
                         "text/plain; charset=utf-8",
                         "Failed applying firmware gate");
  }
  free(raw);
  free(gated);
}

static void handle_loopback_client(int client_fd,
                                   const pf_bundle_manifest_t *manifest) {
  struct timeval tv;
  tv.tv_sec = 5;
  tv.tv_usec = 0;
  setsockopt(client_fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof(tv));
  setsockopt(client_fd, SOL_SOCKET, SO_SNDTIMEO, &tv, sizeof(tv));

  char req[4096];
  ssize_t n = recv(client_fd, req, sizeof(req) - 1, 0);
  if (n <= 0) {
    close(client_fd);
    return;
  }
  req[n] = '\0';

  char method[16] = {0};
  char raw_path[512] = {0};
  if (sscanf(req, "%15s %511s", method, raw_path) != 2) {
    send_simple_response(client_fd, 400, "Bad Request",
                         "text/plain; charset=utf-8", "Bad Request");
    close(client_fd);
    return;
  }

  bool force_override = false;
  char *q = strchr(raw_path, '?');
  if (q != NULL) {
    if (strstr(q + 1, "force=1") != NULL) {
      force_override = true;
    }
    *q = '\0';
  }

  pf_elnino_logf("HTTP %s %s%s", method, raw_path,
                 force_override ? "?force=1" : "");

  if (strcasecmp(method, "POST") == 0 && strcmp(raw_path, "/repair") == 0) {
    const char *body = strstr(req, "\r\n\r\n");
    if (body == NULL || strstr(body + 4, "confirm=1") == NULL) {
      send_simple_response(client_fd, 400, "Bad Request",
                           "application/json; charset=utf-8",
                           "{\"ok\":false,\"error\":\"confirm=1 required\"}");
      close(client_fd);
      return;
    }
    int removed = clear_foreground_webkit_appcache();
    char resp[256];
    snprintf(resp, sizeof(resp),
             "{\"ok\":true,\"removed\":%d,\"reopening\":true}", removed);
    send_simple_response(client_fd, 200, "OK",
                         "application/json; charset=utf-8", resp);
    notify_ps5("PSPackForge: WebKit AppCache cleared. Reopening browser to retry...");
    g_pending_reopen = 1;
    close(client_fd);
    return;
  }

  if (strcasecmp(method, "POST") == 0 && strcmp(raw_path, "/install") == 0) {
    char index_check[PSPF_ELNINO_MAX_PATH];
    snprintf(index_check, sizeof(index_check), "%s/index.html", kWwwDir);
    if (!file_exists_nonempty(kCompleteJsonPath) ||
        !file_exists_nonempty(kPointerHtmlPath) ||
        !file_exists_nonempty(index_check)) {
      pf_elnino_logf("ERROR: /install rejected — staged files incomplete");
      send_simple_response(
          client_fd, 500, "Internal Server Error",
          "application/json; charset=utf-8",
          "{\"ok\":false,\"error\":\"Staged offline files are incomplete\"}");
      close(client_fd);
      return;
    }

    char msg[256] = {0};
    if (register_media_tile(manifest, msg, sizeof(msg)) == 0) {
      char resp[384];
      snprintf(resp, sizeof(resp),
               "{\"ok\":true,\"titleId\":\"%s\",\"message\":\"%s\"}",
               manifest->title_id, msg);
      send_simple_response(client_fd, 200, "OK",
                           "application/json; charset=utf-8", resp);
      notify_ps5("ElNino Offline installed in Media tab! Reboot PS5 once, then launch ElNino Offline.");
      g_install_done = 1;
    } else {
      char resp[384];
      snprintf(resp, sizeof(resp), "{\"ok\":false,\"error\":\"%s\"}", msg);
      send_simple_response(client_fd, 500, "Internal Server Error",
                           "application/json; charset=utf-8", resp);
      notify_ps5("PSPackForge: ElNino cached, but Media-tab registration failed. Check install.log.");
    }
    close(client_fd);
    return;
  }

  if (strcmp(raw_path, "/") == 0 || strcmp(raw_path, "/index.html") == 0) {
    serve_gated_installer_index(client_fd, req, force_override);
  } else if (strcmp(raw_path, "/cache.appcache") == 0) {
    serve_local_file(client_fd, kAppCachePath,
                     "text/cache-manifest; charset=utf-8", true);
  } else if (strcmp(raw_path, "/app") == 0 || strcmp(raw_path, "/app/") == 0 ||
             strcmp(raw_path, "/app/index.html") == 0) {
    serve_local_file(client_fd, kPointerHtmlPath, "text/html; charset=utf-8",
                     false);
  } else if (strcmp(raw_path, "/app/complete.json") == 0) {
    serve_local_file(client_fd, kCompleteJsonPath,
                     "application/json; charset=utf-8", false);
  } else if (strncmp(raw_path, "/elnino/", 8) == 0) {
    const char *rel = raw_path + 8;
    if (rel[0] == '\0') {
      rel = "index.html";
    }
    if (!pf_elnino_safe_relpath(rel)) {
      send_simple_response(client_fd, 400, "Bad Request",
                           "text/plain; charset=utf-8", "Invalid path");
    } else {
      char full[PSPF_ELNINO_MAX_PATH];
      snprintf(full, sizeof(full), "%s/%s", kWwwDir, rel);
      serve_local_file(client_fd, full, NULL, false);
    }
  } else {
    send_simple_response(client_fd, 404, "Not Found",
                         "text/plain; charset=utf-8", "Not Found");
  }

  close(client_fd);
}

static int sync_bundle_from_host(const pf_http_url_t *base,
                                 pf_bundle_manifest_t *manifest,
                                 char *staged_icon_path,
                                 size_t staged_icon_cap) {
  if (pf_elnino_mkdir_p(kBaseDataDir) != 0 || pf_elnino_mkdir_p(kWwwDir) != 0 ||
      pf_elnino_mkdir_p(kPayloadsDir) != 0) {
    pf_elnino_logf("ERROR: failed creating %s subdirectories", kBaseDataDir);
    return -1;
  }

  char *bundle_json = NULL;
  size_t bundle_len = 0;
  if (pf_elnino_http_get_to_buf(base, "/bundle.json", &bundle_json, &bundle_len,
                                512 * 1024) != 0) {
    pf_elnino_logf("ERROR: GET %s/bundle.json failed", base->base_path);
    return -1;
  }
  bool parsed = pf_elnino_parse_bundle_json(bundle_json, manifest);
  free(bundle_json);
  if (!parsed) {
    pf_elnino_logf("ERROR: failed parsing bundle.json");
    return -1;
  }
  pf_elnino_logf("Bundle parsed: title=%s port=%u version=%s files=%zu",
                 manifest->title_id, (unsigned int)manifest->loopback_port,
                 manifest->elnino_version, manifest->file_count);

  if (pf_elnino_http_get_to_file(base, "/installer.html", kInstallerHtmlPath) !=
          0 ||
      pf_elnino_http_get_to_file(base, "/pointer.html", kPointerHtmlPath) !=
          0 ||
      pf_elnino_http_get_to_file(base, "/complete.json", kCompleteJsonPath) !=
          0 ||
      pf_elnino_http_get_to_file(base, "/cache.appcache", kAppCachePath) != 0) {
    pf_elnino_logf("ERROR: failed downloading installer/pointer/complete/appcache");
    return -1;
  }

  snprintf(staged_icon_path, staged_icon_cap, "%s/icon0.png", kBaseDataDir);
  if (pf_elnino_http_get_to_file(base, "/icon0.png", staged_icon_path) != 0) {
    pf_elnino_logf("WARN: failed downloading icon0.png");
    staged_icon_path[0] = '\0';
  }

  for (size_t i = 0; i < manifest->file_count; i++) {
    const pf_bundle_file_t *f = &manifest->files[i];
    char sub[320];
    snprintf(sub, sizeof(sub), "/files/%s", f->path);

    char dst[PSPF_ELNINO_MAX_PATH];
    if (f->is_payload) {
      const char *base_name = strrchr(f->path, '/');
      base_name = (base_name != NULL) ? (base_name + 1) : f->path;
      snprintf(dst, sizeof(dst), "%s/%s", kPayloadsDir, base_name);
    } else {
      snprintf(dst, sizeof(dst), "%s/%s", kWwwDir, f->path);
    }

    if (pf_elnino_http_get_to_file(base, sub, dst) != 0) {
      pf_elnino_logf("ERROR: failed downloading %s -> %s", sub, dst);
      return -1;
    }
  }
  pf_elnino_logf("Synced all %zu bundle files successfully",
                 manifest->file_count);
  return 0;
}

int main(void) {
  signal(SIGPIPE, SIG_IGN);

  (void)pf_elnino_log_open(kLogPath);
#ifdef __PROSPERO__
  int us_mod =
      sceSysmoduleLoadModuleInternal(PF_SYSMODULE_INTERNAL_USER_SERVICE);
  int us_init = sceUserServiceInitialize(NULL);
  pf_elnino_logf("PSPackForge-ElNino-Installer v%s starting (UserService mod=0x%08x init=0x%08x)",
                 PSPF_ELNINO_INSTALLER_VERSION, (unsigned int)us_mod,
                 (unsigned int)us_init);
#else
  pf_elnino_logf("PSPackForge-ElNino-Installer v%s starting (host dry-run)",
                 PSPF_ELNINO_INSTALLER_VERSION);
#endif

  int exit_code = 1;
  int srv = -1;

  char host_url[256];
  if (pf_elnino_get_host_url(host_url, sizeof(host_url), kSourceTxtPath) ==
      NULL) {
    notify_ps5("PSPackForge: Missing ElNino host URL. Push via PSPackForge Jailbreak Host.");
    goto cleanup;
  }
  pf_elnino_logf("Resolved host URL: %s", host_url);

  pf_http_url_t base_url;
  if (!pf_elnino_parse_http_url(host_url, &base_url)) {
    notify_ps5("PSPackForge: Invalid ElNino host URL.");
    goto cleanup;
  }

  notify_ps5("PSPackForge: Syncing ElNino (by BreadJS) for offline install...");

  pf_bundle_manifest_t manifest;
  char staged_icon[PSPF_ELNINO_MAX_PATH] = {0};
  if (sync_bundle_from_host(&base_url, &manifest, staged_icon,
                            sizeof(staged_icon)) != 0) {
    notify_ps5("PSPackForge: Failed syncing ElNino files from PC host. Keep Jailbreak Host running.");
    goto cleanup;
  }

  if (stage_media_tile_metadata(&manifest,
                                staged_icon[0] != '\0' ? staged_icon : NULL) !=
      0) {
    notify_ps5("PSPackForge: Failed writing /user/app/PSPF00014/sce_sys/param.json.");
    goto cleanup;
  }

  srv = socket(AF_INET, SOCK_STREAM, 0);
  if (srv < 0) {
    pf_elnino_logf("ERROR: socket() failed (errno=%d)", errno);
    notify_ps5("PSPackForge: Failed opening loopback socket.");
    goto cleanup;
  }
  int yes = 1;
  setsockopt(srv, SOL_SOCKET, SO_REUSEADDR, &yes, sizeof(yes));

  struct sockaddr_in addr;
  memset(&addr, 0, sizeof(addr));
  addr.sin_family = AF_INET;
  addr.sin_port = htons(manifest.loopback_port);
  addr.sin_addr.s_addr = htonl(0x7f000001u);

  if (bind(srv, (struct sockaddr *)&addr, sizeof(addr)) != 0 ||
      listen(srv, 16) != 0) {
    pf_elnino_logf("ERROR: bind/listen 127.0.0.1:%u failed (errno=%d)",
                   (unsigned int)manifest.loopback_port, errno);
    notify_ps5("PSPackForge: Could not bind 127.0.0.1:18183 for offline caching.");
    goto cleanup;
  }

  char launch_url[128];
  snprintf(launch_url, sizeof(launch_url), "http://127.0.0.1:%u/",
           (unsigned int)manifest.loopback_port);
  notify_ps5("PSPackForge: Opening PS5 browser to cache ElNino offline...");
  (void)launch_ps5_browser_with_retry(launch_url);

  /* Run loopback server until /install completes (or 5-minute safety timeout). */
  time_t deadline = time(NULL) + 300;
  time_t finish_after = 0;

  while (time(NULL) < deadline) {
    if (g_pending_reopen) {
      g_pending_reopen = 0;
      sleep(1);
      (void)launch_ps5_browser_with_retry(launch_url);
    }
    if (g_install_done) {
      if (finish_after == 0) {
        finish_after = time(NULL) + 2;
      } else if (time(NULL) >= finish_after) {
        break;
      }
    }
    fd_set rfds;
    FD_ZERO(&rfds);
    FD_SET(srv, &rfds);
    struct timeval tv;
    tv.tv_sec = 1;
    tv.tv_usec = 0;
    int ready = select(srv + 1, &rfds, NULL, NULL, &tv);
    if (ready > 0 && FD_ISSET(srv, &rfds)) {
      int cfd = accept(srv, NULL, NULL);
      if (cfd >= 0) {
        handle_loopback_client(cfd, &manifest);
      }
    }
  }

  exit_code = g_install_done ? 0 : 1;
  pf_elnino_logf("Installer exiting (install_done=%d, exit_code=%d)",
                 g_install_done, exit_code);

cleanup:
  if (srv >= 0) {
    close(srv);
  }
#ifdef __PROSPERO__
  (void)sceUserServiceTerminate();
#endif
  pf_elnino_log_close();
  return exit_code;
}
