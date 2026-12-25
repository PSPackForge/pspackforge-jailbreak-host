/* SPDX-License-Identifier: GPL-3.0-or-later */
/*
 * PSPackForge ElNino Offline Installer — Clean-Room PS5 Payload Core
 * Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.
 */

#define _POSIX_C_SOURCE 200809L

#include "installer_core.h"

#include <arpa/inet.h>
#include <ctype.h>
#include <errno.h>
#include <netdb.h>
#include <netinet/in.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

/* Fixed 256-byte NUL-padded slot patched in-memory by PSPackForge Jailbreak Host. */
__attribute__((used))
char g_pspf_elnino_host_cfg[PSPF_ELNINO_HOST_SLOT_LEN] =
    "PSPF_ELNINO_HOST_URL=http://127.0.0.1:80/pspf-offline";

static const char *kHostPrefix = "PSPF_ELNINO_HOST_URL=";
static FILE *g_log_fp = NULL;
static size_t g_log_bytes_written = 0;
static const size_t kMaxLogBytes = 256 * 1024;

int pf_elnino_log_open(const char *log_path) {
  pf_elnino_log_close();
  if (log_path == NULL || log_path[0] == '\0') {
    return -1;
  }
  if (pf_elnino_ensure_parent_dirs(log_path) != 0) {
    return -1;
  }
  g_log_fp = fopen(log_path, "wb");
  g_log_bytes_written = 0;
  return g_log_fp != NULL ? 0 : -1;
}

void pf_elnino_logf(const char *fmt, ...) {
  char msg[1024];
  va_list ap;
  va_start(ap, fmt);
  vsnprintf(msg, sizeof(msg), fmt, ap);
  va_end(ap);

  time_t now = time(NULL);
  struct tm tm_buf;
  char ts[32] = "0000-00-00 00:00:00";
  if (gmtime_r(&now, &tm_buf) != NULL) {
    strftime(ts, sizeof(ts), "%Y-%m-%d %H:%M:%S", &tm_buf);
  }

  fprintf(stdout, "[%s] [PSPackForge-ElNino] %s\n", ts, msg);
  fflush(stdout);

  if (g_log_fp != NULL && g_log_bytes_written < kMaxLogBytes) {
    int n = fprintf(g_log_fp, "[%s] %s\n", ts, msg);
    if (n > 0) {
      g_log_bytes_written += (size_t)n;
    }
    fflush(g_log_fp);
  }
}

void pf_elnino_log_close(void) {
  if (g_log_fp != NULL) {
    fclose(g_log_fp);
    g_log_fp = NULL;
  }
}

const char *pf_elnino_get_host_url(char *out, size_t out_cap,
                                   const char *fallback_source_file) {
  if (out == NULL || out_cap == 0) {
    return NULL;
  }
  out[0] = '\0';

  const size_t prefix_len = strlen(kHostPrefix);
  if (strncmp(g_pspf_elnino_host_cfg, kHostPrefix, prefix_len) == 0) {
    const char *val = g_pspf_elnino_host_cfg + prefix_len;
    if (strncmp(val, "http://", 7) == 0 &&
        strcmp(val, "http://127.0.0.1:80/pspf-offline") != 0) {
      snprintf(out, out_cap, "%s", val);
      return out;
    }
  }

  if (fallback_source_file != NULL) {
    FILE *fp = fopen(fallback_source_file, "rb");
    if (fp != NULL) {
      char line[256];
      if (fgets(line, sizeof(line), fp) != NULL) {
        size_t len = strlen(line);
        while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r' ||
                           line[len - 1] == ' ' || line[len - 1] == '\t')) {
          line[--len] = '\0';
        }
        if (strncmp(line, "http://", 7) == 0) {
          fclose(fp);
          snprintf(out, out_cap, "%s", line);
          return out;
        }
      }
      fclose(fp);
    }
  }

  if (strncmp(g_pspf_elnino_host_cfg, kHostPrefix, prefix_len) == 0) {
    snprintf(out, out_cap, "%s", g_pspf_elnino_host_cfg + prefix_len);
    return out;
  }
  return NULL;
}

bool pf_elnino_parse_http_url(const char *url, pf_http_url_t *out) {
  if (url == NULL || out == NULL) {
    return false;
  }
  memset(out, 0, sizeof(*out));
  if (strncmp(url, "http://", 7) != 0) {
    return false;
  }
  const char *p = url + 7;
  const char *slash = strchr(p, '/');
  const char *host_end = slash != NULL ? slash : (p + strlen(p));
  const char *colon = NULL;
  for (const char *c = p; c < host_end; c++) {
    if (*c == ':') {
      colon = c;
      break;
    }
  }

  size_t host_len = (size_t)((colon != NULL ? colon : host_end) - p);
  if (host_len == 0 || host_len >= sizeof(out->host)) {
    return false;
  }
  memcpy(out->host, p, host_len);
  out->host[host_len] = '\0';

  if (colon != NULL) {
    char port_buf[16];
    size_t port_len = (size_t)(host_end - (colon + 1));
    if (port_len == 0 || port_len >= sizeof(port_buf)) {
      return false;
    }
    memcpy(port_buf, colon + 1, port_len);
    port_buf[port_len] = '\0';
    char *endptr = NULL;
    long parsed = strtol(port_buf, &endptr, 10);
    if (endptr == port_buf || *endptr != '\0' || parsed <= 0 || parsed > 65535) {
      return false;
    }
    out->port = (uint16_t)parsed;
  } else {
    out->port = 80;
  }

  if (slash != NULL) {
    size_t path_len = strlen(slash);
    while (path_len > 1 && slash[path_len - 1] == '/') {
      path_len--;
    }
    if (path_len >= sizeof(out->base_path)) {
      return false;
    }
    memcpy(out->base_path, slash, path_len);
    out->base_path[path_len] = '\0';
    if (strcmp(out->base_path, "/") == 0) {
      out->base_path[0] = '\0';
    }
  } else {
    out->base_path[0] = '\0';
  }
  return true;
}

bool pf_elnino_safe_relpath(const char *rel) {
  if (rel == NULL || rel[0] == '\0' || rel[0] == '/') {
    return false;
  }
  const char *seg_start = rel;
  for (const char *p = rel;; p++) {
    unsigned char ch = (unsigned char)*p;
    if (ch == '\0' || ch == '/') {
      size_t seg_len = (size_t)(p - seg_start);
      if (seg_len == 0) {
        return false;
      }
      if (seg_start[0] == '.') {
        return false;
      }
      if (ch == '\0') {
        break;
      }
      seg_start = p + 1;
    } else if (ch < 0x20 || ch == 0x7f || ch == '\\' || ch == '?' ||
               ch == '#') {
      return false;
    }
  }
  return true;
}

bool pf_elnino_extract_http_header(const char *http_req,
                                   const char *header_name, char *out,
                                   size_t out_cap) {
  if (http_req == NULL || header_name == NULL || out == NULL || out_cap == 0) {
    return false;
  }
  out[0] = '\0';
  size_t name_len = strlen(header_name);
  const char *line = strstr(http_req, "\r\n");
  if (line == NULL) {
    return false;
  }
  line += 2;
  while (*line != '\0') {
    if (line[0] == '\r' && line[1] == '\n') {
      break;
    }
    const char *eol = strstr(line, "\r\n");
    size_t line_len = eol != NULL ? (size_t)(eol - line) : strlen(line);
    if (line_len > name_len && strncasecmp(line, header_name, name_len) == 0 &&
        line[name_len] == ':') {
      const char *val = line + name_len + 1;
      const char *end = line + line_len;
      while (val < end && (*val == ' ' || *val == '\t')) {
        val++;
      }
      while (end > val && (end[-1] == ' ' || end[-1] == '\t')) {
        end--;
      }
      size_t vlen = (size_t)(end - val);
      if (vlen >= out_cap) {
        vlen = out_cap - 1;
      }
      memcpy(out, val, vlen);
      out[vlen] = '\0';
      return vlen > 0;
    }
    if (eol == NULL) {
      break;
    }
    line = eol + 2;
  }
  return false;
}

bool pf_elnino_parse_ps5_fw(const char *user_agent, uint16_t *out_code,
                            char *out_label, size_t label_cap) {
  if (user_agent == NULL) {
    return false;
  }
  const char *marker = "PlayStation 5/";
  const char *hit = strstr(user_agent, marker);
  if (hit == NULL) {
    return false;
  }
  const char *p = hit + strlen(marker);
  if (!isdigit((unsigned char)*p)) {
    return false;
  }
  unsigned int major = 0;
  while (isdigit((unsigned char)*p) && major < 100u) {
    major = major * 10u + (unsigned int)(*p - '0');
    p++;
  }
  if (*p != '.') {
    return false;
  }
  p++;
  if (!isdigit((unsigned char)*p)) {
    return false;
  }
  unsigned int minor = 0;
  int minor_digits = 0;
  while (isdigit((unsigned char)*p) && minor_digits < 2) {
    minor = minor * 10u + (unsigned int)(*p - '0');
    minor_digits++;
    p++;
  }
  if (major > 99u || minor > 99u) {
    return false;
  }
  if (out_code != NULL) {
    *out_code = (uint16_t)(major * 100u + minor);
  }
  if (out_label != NULL && label_cap > 0) {
    snprintf(out_label, label_cap, "%u.%02u", major, minor);
  }
  return true;
}

bool pf_elnino_is_fw_supported(uint16_t fw_code) {
  return fw_code >= PSPF_ELNINO_FW_MIN && fw_code <= PSPF_ELNINO_FW_MAX;
}

int pf_elnino_gate_installer_html(const char *raw_html, const char *blocked_fw,
                                  char *out, size_t out_cap) {
  if (raw_html == NULL || out == NULL || out_cap == 0) {
    return -1;
  }
  if (blocked_fw == NULL || blocked_fw[0] == '\0') {
    int n = snprintf(out, out_cap, "%s", raw_html);
    return (n < 0 || (size_t)n >= out_cap) ? -1 : n;
  }

  /* Sanitize blocked_fw label to digits and dots before injecting into JS. */
  char safe_fw[32];
  size_t sidx = 0;
  for (const char *c = blocked_fw; *c != '\0' && sidx + 1 < sizeof(safe_fw);
       c++) {
    if (isalnum((unsigned char)*c) || *c == '.' || *c == '-' || *c == '_') {
      safe_fw[sidx++] = *c;
    }
  }
  safe_fw[sidx] = '\0';
  if (safe_fw[0] == '\0') {
    snprintf(safe_fw, sizeof(safe_fw), "unknown");
  }

  const char *manifest_needle = " manifest=\"/cache.appcache\"";
  const char *manifest_pos = strstr(raw_html, manifest_needle);
  const char *head_needle = "<head>";
  const char *head_pos = strstr(raw_html, head_needle);

  size_t written = 0;
  const char *cursor = raw_html;

  if (manifest_pos != NULL) {
    size_t pre = (size_t)(manifest_pos - cursor);
    if (written + pre >= out_cap) {
      return -1;
    }
    memcpy(out + written, cursor, pre);
    written += pre;
    cursor = manifest_pos + strlen(manifest_needle);
  }

  if (head_pos != NULL && head_pos >= cursor) {
    size_t to_head_end = (size_t)(head_pos - cursor) + strlen(head_needle);
    if (written + to_head_end >= out_cap) {
      return -1;
    }
    memcpy(out + written, cursor, to_head_end);
    written += to_head_end;
    cursor = head_pos + strlen(head_needle);

    char inject[128];
    int ilen = snprintf(inject, sizeof(inject),
                        "\n  <script>window.__PSPF_FW_BLOCKED='%s';</script>",
                        safe_fw);
    if (ilen <= 0 || written + (size_t)ilen >= out_cap) {
      return -1;
    }
    memcpy(out + written, inject, (size_t)ilen);
    written += (size_t)ilen;
  }

  size_t rem = strlen(cursor);
  if (written + rem >= out_cap) {
    return -1;
  }
  memcpy(out + written, cursor, rem);
  written += rem;
  out[written] = '\0';
  return (int)written;
}

int pf_elnino_clear_webkit_appcache_dir(const char *user_home_dir) {
  if (user_home_dir == NULL || user_home_dir[0] == '\0') {
    return -1;
  }
  static const char *kRelTargets[] = {
      "webkit/webbrowser/appcache/ApplicationCache.db",
      "webkit/webbrowser/appcache/ApplicationCache.db-wal",
      "webkit/webbrowser/appcache/ApplicationCache.db-shm",
      "webkit/appcache/ApplicationCache.db",
      "webkit/appcache/ApplicationCache.db-wal",
      "webkit/appcache/ApplicationCache.db-shm",
      "webkit/webbrowser/ApplicationCache.db",
      "webkit/webbrowser/ApplicationCache.db-wal",
      "webkit/webbrowser/ApplicationCache.db-shm",
  };
  int removed = 0;
  for (size_t i = 0; i < sizeof(kRelTargets) / sizeof(kRelTargets[0]); i++) {
    char full[PSPF_ELNINO_MAX_PATH];
    int n = snprintf(full, sizeof(full), "%s/%s", user_home_dir, kRelTargets[i]);
    if (n <= 0 || (size_t)n >= sizeof(full)) {
      continue;
    }
    if (unlink(full) == 0) {
      removed++;
      pf_elnino_logf("Cleared WebKit AppCache file: %s", full);
    }
  }
  return removed;
}

static bool extract_json_string_in_span(const char *start, const char *end,
                                        const char *key, char *out,
                                        size_t out_cap) {
  char pattern[96];
  int plen = snprintf(pattern, sizeof(pattern), "\"%s\"", key);
  if (plen <= 0 || (size_t)plen >= sizeof(pattern)) {
    return false;
  }
  const char *p = start;
  while (p < end) {
    const char *hit = strstr(p, pattern);
    if (hit == NULL || hit >= end) {
      return false;
    }
    const char *q = hit + plen;
    while (q < end && (*q == ' ' || *q == '\t' || *q == '\r' || *q == '\n')) {
      q++;
    }
    if (q < end && *q == ':') {
      q++;
      while (q < end && (*q == ' ' || *q == '\t' || *q == '\r' || *q == '\n')) {
        q++;
      }
      if (q < end && *q == '"') {
        q++;
        size_t idx = 0;
        while (q < end && *q != '"') {
          if (*q == '\\' && (q + 1) < end) {
            q++;
          }
          if (idx + 1 < out_cap) {
            out[idx++] = *q;
          }
          q++;
        }
        out[idx] = '\0';
        return true;
      }
    }
    p = hit + 1;
  }
  return false;
}

static bool extract_json_u16_in_span(const char *start, const char *end,
                                     const char *key, uint16_t *out) {
  char pattern[96];
  int plen = snprintf(pattern, sizeof(pattern), "\"%s\"", key);
  if (plen <= 0 || (size_t)plen >= sizeof(pattern)) {
    return false;
  }
  const char *hit = strstr(start, pattern);
  if (hit == NULL || hit >= end) {
    return false;
  }
  const char *q = hit + plen;
  while (q < end && (*q == ' ' || *q == '\t' || *q == '\r' || *q == '\n')) {
    q++;
  }
  if (q >= end || *q != ':') {
    return false;
  }
  q++;
  while (q < end && (*q == ' ' || *q == '\t' || *q == '\r' || *q == '\n')) {
    q++;
  }
  if (q >= end || !isdigit((unsigned char)*q)) {
    return false;
  }
  long val = strtol(q, NULL, 10);
  if (val <= 0 || val > 65535) {
    return false;
  }
  *out = (uint16_t)val;
  return true;
}

bool pf_elnino_parse_bundle_json(const char *json, pf_bundle_manifest_t *out) {
  if (json == NULL || out == NULL) {
    return false;
  }
  memset(out, 0, sizeof(*out));
  snprintf(out->title_id, sizeof(out->title_id), "%s", PSPF_ELNINO_TITLE_ID);
  snprintf(out->app_title, sizeof(out->app_title), "%s", PSPF_ELNINO_APP_TITLE);
  snprintf(out->elnino_version, sizeof(out->elnino_version), "%s", "local");
  out->loopback_port = PSPF_ELNINO_LOOPBACK_PORT;

  const char *json_end = json + strlen(json);
  const char *files_key = strstr(json, "\"files\"");
  const char *header_end = files_key != NULL ? files_key : json_end;

  (void)extract_json_string_in_span(json, header_end, "titleId", out->title_id,
                                    sizeof(out->title_id));
  (void)extract_json_string_in_span(json, header_end, "appTitle", out->app_title,
                                    sizeof(out->app_title));
  (void)extract_json_string_in_span(json, header_end, "elninoVersion",
                                    out->elnino_version,
                                    sizeof(out->elnino_version));
  (void)extract_json_u16_in_span(json, header_end, "loopbackPort",
                                 &out->loopback_port);

  if (files_key == NULL) {
    return false;
  }
  const char *arr_start = strchr(files_key, '[');
  if (arr_start == NULL) {
    return false;
  }
  const char *p = arr_start + 1;
  while (*p != '\0' && *p != ']' && out->file_count < PSPF_ELNINO_MAX_FILES) {
    const char *obj_start = strchr(p, '{');
    if (obj_start == NULL) {
      break;
    }
    const char *arr_close = strchr(p, ']');
    if (arr_close != NULL && arr_close < obj_start) {
      break;
    }
    const char *obj_end = strchr(obj_start, '}');
    if (obj_end == NULL) {
      break;
    }

    char path_val[256];
    char kind_val[32];
    path_val[0] = '\0';
    kind_val[0] = '\0';
    if (extract_json_string_in_span(obj_start, obj_end, "path", path_val,
                                    sizeof(path_val)) &&
        pf_elnino_safe_relpath(path_val)) {
      (void)extract_json_string_in_span(obj_start, obj_end, "kind", kind_val,
                                        sizeof(kind_val));
      pf_bundle_file_t *slot = &out->files[out->file_count++];
      snprintf(slot->path, sizeof(slot->path), "%s", path_val);
      slot->is_payload = (strcmp(kind_val, "payload") == 0);
    }
    p = obj_end + 1;
  }

  return out->file_count > 0;
}

int pf_elnino_build_param_json(const char *title_id, const char *app_title,
                               uint16_t loopback_port, const char *version,
                               char *out, size_t out_cap) {
  if (title_id == NULL || app_title == NULL || out == NULL || out_cap == 0) {
    return -1;
  }
  const char *ver = (version != NULL && version[0] != '\0') ? version : "local";
  int n = snprintf(
      out, out_cap,
      "{\n"
      "  \"applicationCategoryType\": 65536,\n"
      "  \"applicationDrmType\": \"standard\",\n"
      "  \"attribute\": 0,\n"
      "  \"attribute2\": 0,\n"
      "  \"attribute3\": 0,\n"
      "  \"contentId\": \"IV0000-%s_00-PSPFELNINOOFFLIN\",\n"
      "  \"contentVersion\": \"01.000.000\",\n"
      "  \"deeplinkUri\": \"http://127.0.0.1:%u/app/index.html\",\n"
      "  \"localizedParameters\": {\n"
      "    \"defaultLanguage\": \"en-US\",\n"
      "    \"en-US\": {\n"
      "      \"titleName\": \"%s\"\n"
      "    }\n"
      "  },\n"
      "  \"masterVersion\": \"01.00\",\n"
      "  \"originAttribution\": \"ElNino (%s) by BreadJS, Ascend & GK1899 (https://github.com/BreadJS/elnino, GPL-3.0); offline cacher & Media app installer by PSPackForge (https://pspackforge.com)\",\n"
      "  \"titleId\": \"%s\"\n"
      "}\n",
      title_id, (unsigned int)loopback_port, app_title, ver, title_id);
  if (n < 0 || (size_t)n >= out_cap) {
    return -1;
  }
  return n;
}

const char *pf_elnino_mime_for_path(const char *path) {
  if (path == NULL) {
    return "application/octet-stream";
  }
  const char *dot = strrchr(path, '.');
  if (dot == NULL) {
    return "application/octet-stream";
  }
  if (strcasecmp(dot, ".html") == 0 || strcasecmp(dot, ".htm") == 0)
    return "text/html; charset=utf-8";
  if (strcasecmp(dot, ".js") == 0 || strcasecmp(dot, ".mjs") == 0)
    return "application/javascript; charset=utf-8";
  if (strcasecmp(dot, ".css") == 0)
    return "text/css; charset=utf-8";
  if (strcasecmp(dot, ".json") == 0)
    return "application/json; charset=utf-8";
  if (strcasecmp(dot, ".appcache") == 0 || strcasecmp(dot, ".manifest") == 0)
    return "text/cache-manifest; charset=utf-8";
  if (strcasecmp(dot, ".png") == 0)
    return "image/png";
  if (strcasecmp(dot, ".svg") == 0)
    return "image/svg+xml";
  if (strcasecmp(dot, ".wasm") == 0)
    return "application/wasm";
  return "application/octet-stream";
}

int pf_elnino_mkdir_p(const char *dir_path) {
  if (dir_path == NULL || dir_path[0] == '\0') {
    return -1;
  }
  char tmp[PSPF_ELNINO_MAX_PATH];
  int len = snprintf(tmp, sizeof(tmp), "%s", dir_path);
  if (len <= 0 || (size_t)len >= sizeof(tmp)) {
    return -1;
  }
  for (char *p = tmp + 1; *p != '\0'; p++) {
    if (*p == '/') {
      *p = '\0';
      if (mkdir(tmp, 0777) != 0 && errno != EEXIST) {
        return -1;
      }
      *p = '/';
    }
  }
  if (mkdir(tmp, 0777) != 0 && errno != EEXIST) {
    return -1;
  }
  return 0;
}

int pf_elnino_ensure_parent_dirs(const char *file_path) {
  if (file_path == NULL) {
    return -1;
  }
  char tmp[PSPF_ELNINO_MAX_PATH];
  int len = snprintf(tmp, sizeof(tmp), "%s", file_path);
  if (len <= 0 || (size_t)len >= sizeof(tmp)) {
    return -1;
  }
  char *slash = strrchr(tmp, '/');
  if (slash == NULL || slash == tmp) {
    return 0;
  }
  *slash = '\0';
  return pf_elnino_mkdir_p(tmp);
}

static int connect_tcp(const char *host, uint16_t port) {
  int fd = socket(AF_INET, SOCK_STREAM, 0);
  if (fd < 0) {
    return -1;
  }
  struct timeval tv;
  tv.tv_sec = 10;
  tv.tv_usec = 0;
  setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof(tv));
  setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, sizeof(tv));

  struct sockaddr_in addr;
  memset(&addr, 0, sizeof(addr));
  addr.sin_family = AF_INET;
  addr.sin_port = htons(port);
  if (inet_pton(AF_INET, host, &addr.sin_addr) != 1) {
    struct addrinfo hints;
    memset(&hints, 0, sizeof(hints));
    hints.ai_family = AF_INET;
    hints.ai_socktype = SOCK_STREAM;
    struct addrinfo *res = NULL;
    if (getaddrinfo(host, NULL, &hints, &res) != 0 || res == NULL) {
      close(fd);
      return -1;
    }
    memcpy(&addr.sin_addr,
           &((struct sockaddr_in *)res->ai_addr)->sin_addr,
           sizeof(addr.sin_addr));
    freeaddrinfo(res);
  }

  if (connect(fd, (struct sockaddr *)&addr, sizeof(addr)) != 0) {
    close(fd);
    return -1;
  }
  return fd;
}

static int send_all_fd(int fd, const char *buf, size_t len) {
  size_t sent = 0;
  while (sent < len) {
    ssize_t w = send(fd, buf + sent, len - sent, 0);
    if (w <= 0) {
      return -1;
    }
    sent += (size_t)w;
  }
  return 0;
}

static int http_get_common(const pf_http_url_t *base, const char *sub_path,
                           FILE *dst_fp, char **out_buf, size_t *out_len,
                           size_t max_bytes) {
  if (base == NULL || sub_path == NULL) {
    return -1;
  }
  int fd = connect_tcp(base->host, base->port);
  if (fd < 0) {
    return -1;
  }

  char req[1024];
  int rlen = snprintf(req, sizeof(req),
                      "GET %s%s HTTP/1.1\r\n"
                      "Host: %s:%u\r\n"
                      "User-Agent: PSPackForge-ElNino-Installer/" PSPF_ELNINO_INSTALLER_VERSION "\r\n"
                      "Connection: close\r\n\r\n",
                      base->base_path, sub_path, base->host,
                      (unsigned int)base->port);
  if (rlen <= 0 || (size_t)rlen >= sizeof(req) ||
      send_all_fd(fd, req, (size_t)rlen) != 0) {
    close(fd);
    return -1;
  }

  char hdr_buf[8192];
  size_t hdr_used = 0;
  char *body_start = NULL;
  while (hdr_used + 1 < sizeof(hdr_buf)) {
    ssize_t n = recv(fd, hdr_buf + hdr_used, sizeof(hdr_buf) - 1 - hdr_used, 0);
    if (n <= 0) {
      break;
    }
    hdr_used += (size_t)n;
    hdr_buf[hdr_used] = '\0';
    body_start = strstr(hdr_buf, "\r\n\r\n");
    if (body_start != NULL) {
      body_start += 4;
      break;
    }
  }
  if (body_start == NULL) {
    close(fd);
    return -1;
  }

  int status_code = 0;
  if (sscanf(hdr_buf, "HTTP/%*d.%*d %d", &status_code) != 1 ||
      status_code != 200) {
    close(fd);
    return -1;
  }

  size_t init_body_len = hdr_used - (size_t)(body_start - hdr_buf);
  size_t total = 0;
  char *mem = NULL;
  size_t mem_cap = 0;

  if (dst_fp != NULL) {
    if (init_body_len > 0) {
      if (fwrite(body_start, 1, init_body_len, dst_fp) != init_body_len) {
        close(fd);
        return -1;
      }
      total += init_body_len;
    }
    char chunk[16384];
    for (;;) {
      ssize_t n = recv(fd, chunk, sizeof(chunk), 0);
      if (n <= 0) {
        break;
      }
      if (fwrite(chunk, 1, (size_t)n, dst_fp) != (size_t)n) {
        close(fd);
        return -1;
      }
      total += (size_t)n;
    }
  } else if (out_buf != NULL) {
    mem_cap = init_body_len + 4096;
    if (mem_cap > max_bytes + 1) {
      mem_cap = max_bytes + 1;
    }
    mem = (char *)malloc(mem_cap);
    if (mem == NULL) {
      close(fd);
      return -1;
    }
    if (init_body_len > max_bytes) {
      free(mem);
      close(fd);
      return -1;
    }
    if (init_body_len > 0) {
      memcpy(mem, body_start, init_body_len);
      total = init_body_len;
    }
    char chunk[8192];
    for (;;) {
      ssize_t n = recv(fd, chunk, sizeof(chunk), 0);
      if (n <= 0) {
        break;
      }
      if (total + (size_t)n > max_bytes) {
        free(mem);
        close(fd);
        return -1;
      }
      if (total + (size_t)n + 1 > mem_cap) {
        size_t new_cap = (total + (size_t)n + 1) * 2;
        if (new_cap > max_bytes + 1) {
          new_cap = max_bytes + 1;
        }
        char *grown = (char *)realloc(mem, new_cap);
        if (grown == NULL) {
          free(mem);
          close(fd);
          return -1;
        }
        mem = grown;
        mem_cap = new_cap;
      }
      memcpy(mem + total, chunk, (size_t)n);
      total += (size_t)n;
    }
    mem[total] = '\0';
    *out_buf = mem;
    if (out_len != NULL) {
      *out_len = total;
    }
  }

  close(fd);
  return 0;
}

int pf_elnino_http_get_to_buf(const pf_http_url_t *base, const char *sub_path,
                              char **out_buf, size_t *out_len,
                              size_t max_bytes) {
  return http_get_common(base, sub_path, NULL, out_buf, out_len, max_bytes);
}

int pf_elnino_http_get_to_file(const pf_http_url_t *base, const char *sub_path,
                               const char *dst_path) {
  if (pf_elnino_ensure_parent_dirs(dst_path) != 0) {
    return -1;
  }
  FILE *fp = fopen(dst_path, "wb");
  if (fp == NULL) {
    return -1;
  }
  int rc = http_get_common(base, sub_path, fp, NULL, NULL, 0);
  fclose(fp);
  if (rc != 0) {
    unlink(dst_path);
  }
  return rc;
}
