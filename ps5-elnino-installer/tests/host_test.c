/* SPDX-License-Identifier: GPL-3.0-or-later */
/*
 * Host unit tests for PSPackForge ElNino Offline Installer C core.
 * Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.
 */

#define _POSIX_C_SOURCE 200809L

#include "installer_core.h"

#include <arpa/inet.h>
#include <assert.h>
#include <netinet/in.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <unistd.h>

typedef struct {
  int listen_fd;
} mini_srv_ctx_t;

static void *mini_http_server(void *arg) {
  mini_srv_ctx_t *ctx = (mini_srv_ctx_t *)arg;
  int cfd = accept(ctx->listen_fd, NULL, NULL);
  if (cfd >= 0) {
    char req[512];
    (void)recv(cfd, req, sizeof(req) - 1, 0);
    const char *resp =
        "HTTP/1.1 200 OK\r\n"
        "Content-Type: text/plain\r\n"
        "Content-Length: 14\r\n"
        "Connection: close\r\n\r\n"
        "hello-elnino!\n";
    (void)send(cfd, resp, strlen(resp), 0);
    close(cfd);
  }
  return NULL;
}

int main(void) {
  /* 1. URL parsing */
  pf_http_url_t u;
  assert(pf_elnino_parse_http_url("http://192.168.1.42:8080/pspf-offline/", &u));
  assert(strcmp(u.host, "192.168.1.42") == 0);
  assert(u.port == 8080);
  assert(strcmp(u.base_path, "/pspf-offline") == 0);

  assert(pf_elnino_parse_http_url("http://10.0.0.5/pspf-offline", &u));
  assert(strcmp(u.host, "10.0.0.5") == 0);
  assert(u.port == 80);
  assert(!pf_elnino_parse_http_url("https://example.com/", &u));
  assert(!pf_elnino_parse_http_url("http://bad:99999/", &u));

  /* 2. Safe relative path validation */
  assert(pf_elnino_safe_relpath("index.html"));
  assert(pf_elnino_safe_relpath("src/firmware/offsets/14.23.js"));
  assert(!pf_elnino_safe_relpath("/etc/passwd"));
  assert(!pf_elnino_safe_relpath("../secret"));
  assert(!pf_elnino_safe_relpath("src/../secret"));
  assert(!pf_elnino_safe_relpath(".git/config"));
  assert(!pf_elnino_safe_relpath("a\\b"));
  assert(!pf_elnino_safe_relpath("src/main.js?v=1"));

  /* 3. Patched host URL slot */
  char host_url[256];
  snprintf(g_pspf_elnino_host_cfg, sizeof(g_pspf_elnino_host_cfg),
           "PSPF_ELNINO_HOST_URL=http://192.168.1.50:80/pspf-offline");
  assert(pf_elnino_get_host_url(host_url, sizeof(host_url), NULL) != NULL);
  assert(strcmp(host_url, "http://192.168.1.50:80/pspf-offline") == 0);

  /* 4. Bundle JSON parsing */
  const char *sample_json =
      "{\n"
      "  \"titleId\": \"PSPF00014\",\n"
      "  \"appTitle\": \"ElNino Offline\",\n"
      "  \"loopbackPort\": 18183,\n"
      "  \"elninoVersion\": \"9f8e7d6\",\n"
      "  \"files\": [\n"
      "    {\"path\": \"index.html\", \"kind\": \"www\", \"size\": 100},\n"
      "    {\"path\": \"src/main.js\", \"kind\": \"www\", \"size\": 200},\n"
      "    {\"path\": \"../escape.txt\", \"kind\": \"www\", \"size\": 1},\n"
      "    {\"path\": \"payloads/pldmgr_v0.6.6.elf\", \"kind\": \"payload\", \"size\": 500}\n"
      "  ]\n"
      "}\n";
  pf_bundle_manifest_t m;
  assert(pf_elnino_parse_bundle_json(sample_json, &m));
  assert(strcmp(m.title_id, "PSPF00014") == 0);
  assert(strcmp(m.app_title, "ElNino Offline") == 0);
  assert(strcmp(m.elnino_version, "9f8e7d6") == 0);
  assert(m.loopback_port == 18183);
  assert(m.file_count == 3);
  assert(!m.files[0].is_payload && strcmp(m.files[0].path, "index.html") == 0);
  assert(!m.files[1].is_payload && strcmp(m.files[1].path, "src/main.js") == 0);
  assert(m.files[2].is_payload &&
         strcmp(m.files[2].path, "payloads/pldmgr_v0.6.6.elf") == 0);

  /* 5. Media-tab param.json generation with BreadJS/elnino attribution */
  char param_buf[2048];
  int plen = pf_elnino_build_param_json("PSPF00014", "ElNino Offline", 18183,
                                        "9f8e7d6", param_buf, sizeof(param_buf));
  assert(plen > 0);
  assert(strstr(param_buf, "\"applicationCategoryType\": 65536") != NULL);
  assert(strstr(param_buf, "\"deeplinkUri\": \"http://127.0.0.1:18183/app/index.html\"") != NULL);
  assert(strstr(param_buf, "https://github.com/BreadJS/elnino") != NULL);
  assert(strstr(param_buf, "GPL-3.0") != NULL);

  /* 6. MIME mapping */
  assert(strcmp(pf_elnino_mime_for_path("cache.appcache"),
                "text/cache-manifest; charset=utf-8") == 0);
  assert(strcmp(pf_elnino_mime_for_path("src/main.js"),
                "application/javascript; charset=utf-8") == 0);

  /* 7. HTTP User-Agent extraction + PS5 firmware range gate (14.00–14.42) */
  const char *http_req_ok =
      "GET / HTTP/1.1\r\n"
      "Host: 127.0.0.1:18183\r\n"
      "User-Agent: Mozilla/5.0 (PlayStation; PlayStation 5/14.23) AppleWebKit/605.1.15\r\n\r\n";
  char ua_buf[256];
  assert(pf_elnino_extract_http_header(http_req_ok, "user-agent", ua_buf,
                                       sizeof(ua_buf)));
  uint16_t fw_code = 0;
  char fw_label[32] = {0};
  assert(pf_elnino_parse_ps5_fw(ua_buf, &fw_code, fw_label, sizeof(fw_label)));
  assert(fw_code == 1423);
  assert(strcmp(fw_label, "14.23") == 0);
  assert(pf_elnino_is_fw_supported(fw_code));
  assert(pf_elnino_is_fw_supported(1400));
  assert(pf_elnino_is_fw_supported(1442));
  assert(!pf_elnino_is_fw_supported(1360));
  assert(!pf_elnino_is_fw_supported(1450));

  assert(!pf_elnino_parse_ps5_fw("Mozilla/5.0 (Macintosh; Intel Mac OS X)",
                                 &fw_code, fw_label, sizeof(fw_label)));

  /* 8. HTML firmware gate strips manifest="/cache.appcache" & sets global flag */
  const char *raw_installer =
      "<!doctype html>\n<html lang=\"en\" manifest=\"/cache.appcache\">\n<head><title>x</title></head><body></body></html>";
  char gated[1024];
  int glen =
      pf_elnino_gate_installer_html(raw_installer, "10.01", gated, sizeof(gated));
  assert(glen > 0);
  assert(strstr(gated, "manifest=\"/cache.appcache\"") == NULL);
  assert(strstr(gated, "window.__PSPF_FW_BLOCKED='10.01';") != NULL);

  /* 9. Targeted WebKit AppCache repair & persistent diagnostic log */
  char tmp_home[128];
  snprintf(tmp_home, sizeof(tmp_home), "/tmp/pspf_elnino_test_%ld",
           (long)getpid());
  assert(pf_elnino_mkdir_p(tmp_home) == 0);

  char log_path[PSPF_ELNINO_MAX_PATH];
  snprintf(log_path, sizeof(log_path), "%s/install.log", tmp_home);
  assert(pf_elnino_log_open(log_path) == 0);
  pf_elnino_logf("unit-test-marker-%d", 42);

  char db_path[PSPF_ELNINO_MAX_PATH];
  char wal_path[PSPF_ELNINO_MAX_PATH];
  char keep_path[PSPF_ELNINO_MAX_PATH];
  snprintf(db_path, sizeof(db_path),
           "%s/webkit/webbrowser/appcache/ApplicationCache.db", tmp_home);
  snprintf(wal_path, sizeof(wal_path),
           "%s/webkit/webbrowser/appcache/ApplicationCache.db-wal", tmp_home);
  snprintf(keep_path, sizeof(keep_path),
           "%s/webkit/webbrowser/bookmarks.sqlite", tmp_home);
  assert(pf_elnino_ensure_parent_dirs(db_path) == 0);
  FILE *f1 = fopen(db_path, "wb");
  assert(f1 != NULL);
  fputs("db", f1);
  fclose(f1);
  FILE *f2 = fopen(wal_path, "wb");
  assert(f2 != NULL);
  fputs("wal", f2);
  fclose(f2);
  FILE *f3 = fopen(keep_path, "wb");
  assert(f3 != NULL);
  fputs("keep", f3);
  fclose(f3);

  int removed = pf_elnino_clear_webkit_appcache_dir(tmp_home);
  assert(removed == 2);
  struct stat st;
  assert(stat(db_path, &st) != 0);
  assert(stat(wal_path, &st) != 0);
  assert(stat(keep_path, &st) == 0); /* Unrelated user data untouched */
  pf_elnino_log_close();

  FILE *lf = fopen(log_path, "rb");
  assert(lf != NULL);
  char log_buf[1024] = {0};
  size_t log_read = fread(log_buf, 1, sizeof(log_buf) - 1, lf);
  assert(log_read > 0);
  log_buf[log_read] = '\0';
  fclose(lf);
  assert(strstr(log_buf, "unit-test-marker-42") != NULL);
  assert(strstr(log_buf, "Cleared WebKit AppCache file") != NULL);

  /* Cleanup temp files */
  unlink(keep_path);
  unlink(log_path);

  /* 10. End-to-end loopback HTTP GET */
  int lfd = socket(AF_INET, SOCK_STREAM, 0);
  assert(lfd >= 0);
  struct sockaddr_in sa;
  memset(&sa, 0, sizeof(sa));
  sa.sin_family = AF_INET;
  sa.sin_addr.s_addr = htonl(0x7f000001u);
  sa.sin_port = 0;
  assert(bind(lfd, (struct sockaddr *)&sa, sizeof(sa)) == 0);
  assert(listen(lfd, 1) == 0);
  socklen_t slen = sizeof(sa);
  assert(getsockname(lfd, (struct sockaddr *)&sa, &slen) == 0);

  mini_srv_ctx_t ctx = {.listen_fd = lfd};
  pthread_t thr;
  assert(pthread_create(&thr, NULL, mini_http_server, &ctx) == 0);

  pf_http_url_t local;
  snprintf(local.host, sizeof(local.host), "127.0.0.1");
  local.port = ntohs(sa.sin_port);
  snprintf(local.base_path, sizeof(local.base_path), "/pspf-offline");

  char *body = NULL;
  size_t blen = 0;
  assert(pf_elnino_http_get_to_buf(&local, "/test", &body, &blen, 4096) == 0);
  assert(blen == 14);
  assert(strcmp(body, "hello-elnino!\n") == 0);
  free(body);

  pthread_join(thr, NULL);
  close(lfd);

  printf("All 10 PSPackForge ElNino Installer host unit tests passed.\n");
  return 0;
}
