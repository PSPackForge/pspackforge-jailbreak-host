// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import {
  ArrowUpCircle,
  Check,
  Copy,
  Download,
  ExternalLink,
  FolderOpen,
  Info,
  Loader2,
  Monitor,
  Moon,
  Package,
  Pin,
  PinOff,
  Play,
  RefreshCw,
  Rocket,
  Server,
  ShieldCheck,
  Sparkles,
  Square,
  Sun,
  Terminal,
  Trash2,
  Wifi,
  X,
} from "lucide-react";
import * as api from "./api";
import type { AppMeta, HostMode, JailbreakHostStatus } from "./api";
import { BrandEmblem } from "./BrandEmblem";
import { ChangelogModal } from "./ChangelogModal";
import elNinoOfflineIconUrl from "./assets/elnino-offline-icon.svg";

type SendMode = "elfldr" | "binloader" | "payload_manager";
type ThemePreference = "system" | "light" | "dark";

type UpdateState =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "up_to_date" }
  | { kind: "available"; version: string; notes?: string }
  | { kind: "downloading"; version: string; pct?: number }
  | { kind: "ready"; version: string }
  | { kind: "error"; message: string };

const THEME_STORAGE_KEY = "pspf_jb_theme";
const AUTO_UPDATE_STORAGE_KEY = "pspf_jb_auto_update";
const LAST_SEEN_VERSION_KEY = "pspf_jb_last_seen_version";

const FALLBACK_META: AppMeta = {
  appName: "PSPackForge Jailbreak Host",
  version: "0.1.0",
  buildHash: "source",
  buildDate: "2026",
  homepageUrl: "https://pspackforge.com",
  companyUrl: "https://enyutech.com",
  payloadsUrl: "https://payloads.pspackforge.com",
  copyrightNotice:
    "Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez. All rights reserved.",
  licenseSummary:
    "Source-Available under PolyForm Noncommercial License 1.0.0 (noncommercial use only; see LICENSE & NOTICE).",
};

function loadInitialTheme(): ThemePreference {
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "light" || saved === "dark" || saved === "system") {
      return saved;
    }
  } catch {
    // ignore storage errors
  }
  return "system";
}

function loadAutoUpdatePref(): boolean {
  try {
    const saved = window.localStorage.getItem(AUTO_UPDATE_STORAGE_KEY);
    if (saved === "false") return false;
  } catch {
    // ignore
  }
  return true;
}

export function App() {
  const [themePref, setThemePref] = useState<ThemePreference>(loadInitialTheme);
  const [autoCheckUpdates, setAutoCheckUpdates] = useState<boolean>(loadAutoUpdatePref);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [meta, setMeta] = useState<AppMeta>(FALLBACK_META);
  const [status, setStatus] = useState<JailbreakHostStatus | null>(null);
  const [lanIp, setLanIp] = useState("192.168.1.10");
  const [dnsPort, setDnsPort] = useState("53");
  const [httpPort, setHttpPort] = useState("80");
  const [httpsPort, setHttpsPort] = useState("443");
  const [consoleIp, setConsoleIp] = useState("");
  const [sendMode, setSendMode] = useState<SendMode>("elfldr");
  const [payloadPort, setPayloadPort] = useState("9021");
  const [customPath, setCustomPath] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [toast, setToast] = useState<{ ok: boolean; msg: string } | null>(null);
  const [copiedIp, setCopiedIp] = useState(false);
  const [copiedOfflineUrl, setCopiedOfflineUrl] = useState(false);
  const [showAbout, setShowAbout] = useState(false);
  const [showChangelog, setShowChangelog] = useState(false);
  const [changelogAuto, setChangelogAuto] = useState(false);
  const [updateState, setUpdateState] = useState<UpdateState>({ kind: "idle" });

  const pendingUpdateRef = useRef<Update | null>(null);
  const logEndRef = useRef<HTMLDivElement | null>(null);
  const hydratedIp = useRef(false);

  // Sync HTML `.dark` class AND native OS window titlebar theme dynamically (System / Light / Dark)
  useEffect(() => {
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, themePref);
    } catch {
      // ignore
    }

    const mq =
      typeof window.matchMedia === "function"
        ? window.matchMedia("(prefers-color-scheme: dark)")
        : null;

    const applyDomTheme = (osTheme?: "light" | "dark") => {
      const resolvedDark =
        themePref === "dark"
          ? true
          : themePref === "light"
          ? false
          : osTheme
          ? osTheme === "dark"
          : Boolean(mq?.matches);
      document.documentElement.classList.toggle("dark", resolvedDark);
    };

    applyDomTheme();

    let unlistenNative: (() => void) | null = null;
    if (api.isTauri()) {
      const win = getCurrentWindow();
      // `null` restores OS dynamic appearance (e.g., macOS Auto light/dark by time of day)
      void win.setTheme(themePref === "system" ? null : themePref).catch(() => {});
      if (themePref === "system") {
        void win
          .theme()
          .then((t) => {
            if (t === "light" || t === "dark") applyDomTheme(t);
          })
          .catch(() => {});
        void win
          .onThemeChanged(({ payload }) => {
            if (payload === "light" || payload === "dark") {
              applyDomTheme(payload);
            }
          })
          .then((fn) => {
            unlistenNative = fn;
          })
          .catch(() => {});
      }
    }

    const onMediaChange = () => {
      if (themePref === "system") applyDomTheme();
    };
    mq?.addEventListener("change", onMediaChange);

    return () => {
      mq?.removeEventListener("change", onMediaChange);
      if (unlistenNative) unlistenNative();
    };
  }, [themePref]);

  useEffect(() => {
    try {
      window.localStorage.setItem(AUTO_UPDATE_STORAGE_KEY, String(autoCheckUpdates));
    } catch {
      // ignore
    }
  }, [autoCheckUpdates]);

  const checkForUpdates = useCallback(async (silent: boolean) => {
    if (!api.isTauri()) return;
    if (!silent) {
      setUpdateState({ kind: "checking" });
    }
    try {
      const update = await check();
      if (update) {
        pendingUpdateRef.current = update;
        setUpdateState({
          kind: "available",
          version: update.version,
          notes: update.body ?? undefined,
        });
        if (!silent) {
          setToast({
            ok: true,
            msg: `PSPackForge Jailbreak Host v${update.version} is available!`,
          });
        }
      } else {
        pendingUpdateRef.current = null;
        setUpdateState({ kind: "up_to_date" });
        if (!silent) {
          setToast({ ok: true, msg: "PSPackForge Jailbreak Host is up to date." });
        }
      }
    } catch (err) {
      if (silent) {
        setUpdateState({ kind: "idle" });
      } else {
        const msg = `Could not reach update feed: ${String(err)}`;
        setUpdateState({ kind: "error", message: msg });
        setToast({ ok: false, msg });
      }
    }
  }, []);

  const installPendingUpdate = async () => {
    const upd = pendingUpdateRef.current;
    if (!upd) return;
    let downloaded = 0;
    let total = 0;
    setUpdateState({ kind: "downloading", version: upd.version, pct: 0 });
    try {
      await upd.downloadAndInstall((evt) => {
        if (evt.event === "Started") {
          total = evt.data.contentLength ?? 0;
        } else if (evt.event === "Progress") {
          downloaded += evt.data.chunkLength;
          const pct = total > 0 ? Math.min(100, Math.round((downloaded / total) * 100)) : undefined;
          setUpdateState({ kind: "downloading", version: upd.version, pct });
        } else if (evt.event === "Finished") {
          setUpdateState({ kind: "ready", version: upd.version });
        }
      });
      setUpdateState({ kind: "ready", version: upd.version });
      await relaunch();
    } catch (err) {
      const msg = `Update installation failed: ${String(err)}`;
      setUpdateState({ kind: "error", message: msg });
      setToast({ ok: false, msg });
    }
  };

  const refreshStatus = useCallback(async () => {
    if (!api.isTauri()) return;
    try {
      const next = await api.getStatus();
      setStatus(next);
      if (!hydratedIp.current && next.lanIp) {
        setLanIp(next.lanIp);
        if (next.config.consoleIp) setConsoleIp(next.config.consoleIp);
        hydratedIp.current = true;
      }
    } catch (err) {
      setToast({ ok: false, msg: String(err) });
    }
  }, []);

  useEffect(() => {
    if (!api.isTauri()) return;
    void api
      .getAppMeta()
      .then((m) => {
        setMeta(m);
        try {
          const seen = window.localStorage.getItem(LAST_SEEN_VERSION_KEY);
          if (seen && seen !== m.version) {
            setChangelogAuto(true);
            setShowChangelog(true);
          }
          window.localStorage.setItem(LAST_SEEN_VERSION_KEY, m.version);
        } catch {
          // ignore
        }
      })
      .catch(() => {});

    void refreshStatus();
    const timer = window.setInterval(() => {
      void refreshStatus();
    }, 1000);

    if (autoCheckUpdates) {
      void checkForUpdates(true);
    }

    return () => window.clearInterval(timer);
  }, [refreshStatus, autoCheckUpdates, checkForUpdates]);

  useEffect(() => {
    logEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [status?.logs.length]);

  const openExternal = async (url: string) => {
    if (api.isTauri()) {
      await openUrl(url).catch(() => window.open(url, "_blank"));
    } else {
      window.open(url, "_blank");
    }
  };

  const togglePin = async () => {
    if (!api.isTauri()) return;
    const next = !alwaysOnTop;
    try {
      await getCurrentWindow().setAlwaysOnTop(next);
      setAlwaysOnTop(next);
    } catch {
      // ignore
    }
  };

  const runAction = async (label: string, fn: () => Promise<string>) => {
    setBusy(label);
    try {
      const msg = await fn();
      setToast({ ok: true, msg });
      await refreshStatus();
    } catch (err) {
      setToast({ ok: false, msg: String(err) });
    } finally {
      setBusy(null);
    }
  };

  const mode: HostMode = status?.config.hostMode ?? "autoloader";
  const running = status?.running ?? false;

  const handleModeSwitch = (nextMode: HostMode) => {
    if (running || busy || nextMode === mode || !status) return;
    if (nextMode === "webkitty") {
      setSendMode("binloader");
      setPayloadPort("9090");
    } else if (sendMode === "binloader") {
      setSendMode("elfldr");
      setPayloadPort("9021");
    }
    void runAction("mode", async () => {
      await api.setConfig({ ...status.config, hostMode: nextMode });
      return `Switched host mode to ${nextMode.toUpperCase()}.`;
    });
  };

  const handleSync = () => {
    void runAction("sync", async () => {
      const updated = await api.syncMode(mode);
      setStatus(updated);
      return `Synced ${mode.toUpperCase()} assets from upstream.`;
    });
  };

  const handleStartStop = () => {
    if (running) {
      void runAction("stop", async () => {
        const updated = await api.stopHost();
        setStatus(updated);
        return "Jailbreak host stopped.";
      });
    } else {
      void runAction("start", async () => {
        const updated = await api.startHost({
          dnsPort: Number.parseInt(dnsPort, 10) || 53,
          httpPort: Number.parseInt(httpPort, 10) || 80,
          httpsPort: Number.parseInt(httpsPort, 10) || 443,
          lanIp: lanIp.trim() || null,
          wwwDir: null,
        });
        setStatus(updated);
        return `Host listening on ${updated.lanIp} (DNS :${updated.dnsPort}, HTTP :${updated.httpPort}, HTTPS :${updated.httpsPort}).`;
      });
    }
  };

  const handleCopyIp = async () => {
    const val = lanIp.trim();
    if (!val) return;
    await navigator.clipboard.writeText(val);
    setCopiedIp(true);
    setToast({ ok: true, msg: `Copied PC LAN IP (${val}) to clipboard.` });
    window.setTimeout(() => setCopiedIp(false), 1800);
  };

  const handleBrowsePayload = async () => {
    if (!api.isTauri()) return;
    const picked = await openDialog({
      multiple: false,
      title: "Select PS4/PS5 Payload (.elf or .bin)",
      filters: [{ name: "Console Payloads", extensions: ["elf", "bin"] }],
    });
    if (typeof picked === "string") {
      setCustomPath(picked);
    }
  };

  const handleSendModeChange = (next: SendMode) => {
    setSendMode(next);
    setPayloadPort(next === "elfldr" ? "9021" : next === "binloader" ? "9090" : "8084");
  };

  const canPush = !busy && consoleIp.trim().length > 0;
  const parsedPayloadPort = Number.parseInt(payloadPort, 10) || (mode === "webkitty" ? 9090 : 9021);
  const ps4BinLoaderPort = mode === "webkitty" ? parsedPayloadPort : 9090;

  const modeCards: Array<{
    id: HostMode;
    title: string;
    fw: string;
    repo: string;
    files: number;
  }> = [
    {
      id: "autoloader",
      title: "WebKit Autoloader",
      fw: "PS5 3.00–13.60",
      repo: "itsPLK/ps5-webkit-autoloader",
      files: status?.wwwFileCount ?? 0,
    },
    {
      id: "elnino",
      title: "ElNino",
      fw:
        status && status.elninoSupportedFirmwares.length > 0
          ? `PS5 ${status.elninoSupportedFirmwares.join(", ")}`
          : "PS5 14.00–14.42+",
      repo: "BreadJS/elnino",
      files: status?.elninoFileCount ?? 0,
    },
    {
      id: "webkitty",
      title: "WebKitty",
      fw: "PS4 4.50–14.04",
      repo: "ArabPixel/WebKitty",
      files: status?.webkittyFileCount ?? 0,
    },
  ];

  return (
    <div className="flex h-screen flex-col bg-slate-100 text-slate-900 dark:bg-[#070B14] dark:text-slate-100">
      {/* Top Gradient Accent Stripe */}
      <div className="h-[2px] w-full bg-gradient-to-r from-[#4F46E5] via-[#06B6D4] to-[#22D3EE]" />

      {/* Branded Hero Header */}
      <header className="flex shrink-0 items-center justify-between gap-3 border-b border-slate-200/90 bg-white/95 px-5 py-3 backdrop-blur dark:border-slate-800/90 dark:bg-[#0F172A]/95">
        <div className="flex items-center gap-3">
          <BrandEmblem className="h-11 w-11 shrink-0 drop-shadow-[0_0_12px_rgba(6,182,212,0.28)]" />
          <div>
            <div className="flex flex-wrap items-center gap-2">
              <h1 className="font-wordmark text-lg font-bold tracking-tight text-slate-900 dark:text-white">
                PSPackForge
              </h1>
              <span className="rounded-full bg-[#0E7490] px-2.5 py-0.5 text-[11px] font-bold tracking-wide text-white dark:bg-[#06B6D4] dark:text-slate-950">
                JAILBREAK HOST
              </span>
              <span className="rounded-full border border-slate-200 bg-slate-100 px-2 py-0.5 font-mono text-[11px] text-slate-600 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-300">
                v{meta.version}
              </span>
            </div>
            <p className="mt-0.5 text-xs text-slate-600 dark:text-slate-400">
              <span className="font-semibold text-[#0E7490] dark:text-cyan-400">
                by Enyutech LLC
              </span>{" "}
              · Clean-Room Rust DNS &amp; HTTP/HTTPS User&apos;s Guide Host
            </p>
          </div>
        </div>

        <div className="flex items-center gap-1.5">
          <span
            className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] font-semibold ${
              running
                ? "border-emerald-500/40 bg-emerald-500/15 text-emerald-700 dark:text-emerald-300"
                : "border-slate-300 bg-slate-100 text-slate-600 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-400"
            }`}
          >
            <span
              className={`h-2 w-2 rounded-full ${
                running ? "animate-pulse bg-emerald-500" : "bg-slate-400"
              }`}
            />
            {running ? "ONLINE" : "STOPPED"}
          </span>

          {/* 3-Way Dynamic System / Light / Dark Theme Switcher */}
          <div
            role="group"
            aria-label="Color theme preference"
            className="inline-flex items-center rounded-lg border border-slate-200 bg-slate-100 p-0.5 dark:border-slate-700 dark:bg-slate-800/80"
          >
            {(
              [
                ["system", "System (Auto)", Monitor],
                ["light", "Light", Sun],
                ["dark", "Dark", Moon],
              ] as const
            ).map(([id, title, Icon]) => {
              const active = themePref === id;
              return (
                <button
                  key={id}
                  type="button"
                  title={title}
                  aria-label={title}
                  aria-pressed={active}
                  onClick={() => setThemePref(id)}
                  className={`rounded-md p-1.5 transition ${
                    active
                      ? "bg-[#0E7490] text-white shadow-sm dark:bg-[#06B6D4] dark:text-slate-950"
                      : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                  }`}
                >
                  <Icon className="h-3.5 w-3.5" />
                </button>
              );
            })}
          </div>

          <button
            type="button"
            onClick={() => void togglePin()}
            title={alwaysOnTop ? "Unpin window" : "Keep window always on top"}
            aria-label="Toggle always on top"
            className={`inline-flex items-center rounded-lg border p-1.5 text-xs transition ${
              alwaysOnTop
                ? "border-[#0E7490] bg-[#0E7490]/10 text-[#0E7490] dark:border-cyan-400 dark:bg-cyan-400/15 dark:text-cyan-300"
                : "border-slate-200 bg-white text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
            }`}
          >
            {alwaysOnTop ? <PinOff className="h-3.5 w-3.5" /> : <Pin className="h-3.5 w-3.5" />}
          </button>

          <button
            type="button"
            onClick={() => {
              setChangelogAuto(false);
              setShowChangelog(true);
            }}
            title="View What's New & Changelog"
            className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
          >
            <Sparkles className="h-3.5 w-3.5 text-indigo-600 dark:text-cyan-400" />
            What&apos;s New
          </button>

          <button
            type="button"
            onClick={() => void openExternal(meta.homepageUrl)}
            className="inline-flex items-center gap-1 rounded-lg border border-cyan-600/30 bg-cyan-500/10 px-2.5 py-1.5 text-xs font-semibold text-[#0E7490] transition hover:bg-cyan-500/20 dark:border-cyan-400/30 dark:text-cyan-300"
          >
            PSPackForge
            <ExternalLink className="h-3 w-3" />
          </button>

          <button
            type="button"
            onClick={() => setShowAbout(true)}
            className="relative inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
          >
            <Info className="h-3.5 w-3.5" />
            About
            {updateState.kind === "available" && (
              <span className="absolute -right-1 -top-1 h-2.5 w-2.5 rounded-full bg-emerald-500 ring-2 ring-white dark:ring-[#0F172A]" />
            )}
          </button>
        </div>
      </header>

      {/* Main Dashboard */}
      <main className="flex-1 overflow-y-auto px-5 py-4">
        <div className="mx-auto flex max-w-6xl flex-col gap-4">
          {/* Auto-Update Available / Downloading Banner */}
          {(updateState.kind === "available" ||
            updateState.kind === "downloading" ||
            updateState.kind === "ready") && (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-indigo-500/40 bg-indigo-500/10 px-4 py-2.5 text-xs dark:border-cyan-400/40 dark:bg-cyan-500/10">
              <div className="flex items-center gap-2.5">
                <ArrowUpCircle className="h-4 w-4 text-indigo-600 dark:text-cyan-400" />
                <div>
                  <span className="font-bold text-slate-900 dark:text-white">
                    Update v{updateState.version}{" "}
                    {updateState.kind === "downloading"
                      ? `downloading${updateState.pct !== undefined ? ` (${updateState.pct}%)` : "..."}`
                      : updateState.kind === "ready"
                      ? "installed — relaunching..."
                      : "is available!"}
                  </span>
                  {updateState.kind === "available" && updateState.notes && (
                    <span className="ml-2 text-slate-600 dark:text-slate-300">
                      {updateState.notes.slice(0, 120)}
                    </span>
                  )}
                </div>
              </div>
              {updateState.kind === "available" && (
                <button
                  type="button"
                  onClick={() => void installPendingUpdate()}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-[#0E7490] px-3 py-1.5 text-xs font-bold text-white hover:bg-[#155E75] dark:bg-[#06B6D4] dark:text-slate-950"
                >
                  <Download className="h-3.5 w-3.5" />
                  Install &amp; Relaunch
                </button>
              )}
            </div>
          )}

          {/* Feedback Toast */}
          {toast && (
            <div
              className={`flex items-center justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-xs font-medium ${
                toast.ok
                  ? "border-emerald-500/35 bg-emerald-500/10 text-emerald-800 dark:text-emerald-200"
                  : "border-rose-500/40 bg-rose-500/10 text-rose-800 dark:text-rose-200"
              }`}
            >
              <span>{toast.msg}</span>
              <button
                type="button"
                onClick={() => setToast(null)}
                aria-label="Dismiss notification"
                className="rounded p-0.5 hover:bg-black/10 dark:hover:bg-white/10"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          )}

          {/* 1. Host Mode Selector Cards */}
          <section>
            <div className="mb-2 flex items-center justify-between">
              <span className="text-[11px] font-bold tracking-wider text-slate-500 uppercase dark:text-slate-400">
                Exploit Host Mode (Runtime-Fetched Upstream)
              </span>
              {running && (
                <span className="text-xs font-medium text-amber-600 dark:text-amber-400">
                  Stop host to switch exploit mode
                </span>
              )}
            </div>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
              {modeCards.map((c) => {
                const active = mode === c.id;
                const synced = c.files > 0;
                return (
                  <button
                    key={c.id}
                    type="button"
                    disabled={running || !!busy}
                    onClick={() => handleModeSwitch(c.id)}
                    className={`group flex flex-col justify-between rounded-xl border p-3.5 text-left transition ${
                      active
                        ? "border-[#0E7490] bg-cyan-50/80 shadow-[0_0_24px_rgba(6,182,212,0.14)] dark:border-cyan-400 dark:bg-[#0D2334]"
                        : "border-slate-200 bg-white hover:border-cyan-500/50 dark:border-slate-800 dark:bg-[#0F172A] dark:hover:border-cyan-500/40"
                    } ${running ? "cursor-not-allowed opacity-75" : "cursor-pointer"}`}
                  >
                    <div className="flex items-start justify-between gap-2">
                      <div>
                        <div className="font-wordmark text-sm font-bold text-slate-900 dark:text-white">
                          {c.title}
                        </div>
                        <span className="mt-1 inline-block rounded-md border border-slate-200 bg-slate-100 px-2 py-0.5 font-mono text-[11px] font-semibold text-[#0E7490] dark:border-slate-700 dark:bg-slate-800 dark:text-cyan-300">
                          {c.fw}
                        </span>
                      </div>
                      {active && (
                        <span className="rounded-full bg-[#0E7490] px-2 py-0.5 text-[10px] font-bold text-white dark:bg-[#06B6D4] dark:text-slate-950">
                          ACTIVE
                        </span>
                      )}
                    </div>
                    <div className="mt-3 flex items-center justify-between text-[11px]">
                      <span className="font-mono text-slate-500 dark:text-slate-400">{c.repo}</span>
                      <span
                        className={`font-semibold ${
                          synced
                            ? "text-emerald-600 dark:text-emerald-400"
                            : "text-amber-600 dark:text-amber-400"
                        }`}
                      >
                        {synced ? `● ${c.files} files` : "○ Not synced"}
                      </span>
                    </div>
                  </button>
                );
              })}
            </div>
          </section>

          {/* 2. Balanced 2-Column Workspace */}
          <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
            {/* LEFT: Network, Sync & Host Control */}
            <section className="flex flex-col justify-between gap-4 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
              <div>
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <Wifi className="h-4 w-4 text-[#0E7490] dark:text-cyan-400" />
                    <h2 className="font-wordmark text-sm font-bold text-slate-900 dark:text-white">
                      Network &amp; Host Control
                    </h2>
                  </div>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      disabled={running}
                      onClick={() => {
                        setDnsPort("53");
                        setHttpPort("80");
                        setHttpsPort("443");
                      }}
                      className="rounded-md border border-slate-200 bg-slate-50 px-2 py-0.5 font-mono text-[11px] text-slate-700 hover:border-cyan-500 disabled:opacity-50 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300"
                    >
                      53/80/443
                    </button>
                    <button
                      type="button"
                      disabled={running}
                      onClick={() => {
                        setDnsPort("1053");
                        setHttpPort("8080");
                        setHttpsPort("8443");
                      }}
                      className="rounded-md border border-slate-200 bg-slate-50 px-2 py-0.5 font-mono text-[11px] text-slate-700 hover:border-cyan-500 disabled:opacity-50 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300"
                    >
                      1053/8080/8443
                    </button>
                  </div>
                </div>
                <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
                  Strict offline-isolated DNS routes User&apos;s Guide requests to this PC and returns{" "}
                  <code className="font-mono">NXDOMAIN</code> for Sony updates &amp; external hosts.
                </p>

                <div className="mt-3.5 space-y-3">
                  <div>
                    <label
                      htmlFor="lan-ip"
                      className="mb-1 block text-xs font-semibold text-slate-700 dark:text-slate-300"
                    >
                      PC LAN IP Address
                    </label>
                    <div className="flex gap-2">
                      <input
                        id="lan-ip"
                        value={lanIp}
                        disabled={running}
                        onChange={(e) => setLanIp(e.target.value)}
                        placeholder="192.168.1.10"
                        className="flex-1 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 font-mono text-xs text-slate-900 disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E] dark:text-slate-100"
                      />
                      <button
                        type="button"
                        onClick={() => void handleCopyIp()}
                        className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200 dark:hover:bg-slate-700"
                      >
                        {copiedIp ? <Check className="h-3.5 w-3.5 text-emerald-500" /> : <Copy className="h-3.5 w-3.5" />}
                        Copy IP
                      </button>
                    </div>
                  </div>

                  <div className="grid grid-cols-3 gap-2.5">
                    <div>
                      <label htmlFor="dns-port" className="mb-1 block text-[11px] font-medium text-slate-600 dark:text-slate-400">
                        DNS (UDP)
                      </label>
                      <input
                        id="dns-port"
                        value={dnsPort}
                        disabled={running}
                        onChange={(e) => setDnsPort(e.target.value)}
                        className="w-full rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 font-mono text-xs disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E]"
                      />
                    </div>
                    <div>
                      <label htmlFor="http-port" className="mb-1 block text-[11px] font-medium text-slate-600 dark:text-slate-400">
                        HTTP (TCP)
                      </label>
                      <input
                        id="http-port"
                        value={httpPort}
                        disabled={running}
                        onChange={(e) => setHttpPort(e.target.value)}
                        className="w-full rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 font-mono text-xs disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E]"
                      />
                    </div>
                    <div>
                      <label htmlFor="https-port" className="mb-1 block text-[11px] font-medium text-slate-600 dark:text-slate-400">
                        HTTPS (TCP)
                      </label>
                      <input
                        id="https-port"
                        value={httpsPort}
                        disabled={running}
                        onChange={(e) => setHttpsPort(e.target.value)}
                        className="w-full rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 font-mono text-xs disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E]"
                      />
                    </div>
                  </div>

                  <div className="grid grid-cols-2 gap-2.5 pt-1">
                    <button
                      type="button"
                      disabled={!!busy}
                      onClick={handleStartStop}
                      className={`inline-flex items-center justify-center gap-2 rounded-xl px-4 py-2.5 text-xs font-bold shadow-sm transition disabled:opacity-50 ${
                        running
                          ? "bg-rose-600 text-white hover:bg-rose-700"
                          : "bg-[#0E7490] text-white hover:bg-[#155E75] dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
                      }`}
                    >
                      {busy === "start" || busy === "stop" ? (
                        <Loader2 className="h-4 w-4 animate-spin" />
                      ) : running ? (
                        <Square className="h-3.5 w-3.5" />
                      ) : (
                        <Play className="h-3.5 w-3.5" />
                      )}
                      {running ? "Stop Host" : "Start Jailbreak Host"}
                    </button>

                    <button
                      type="button"
                      disabled={!!busy}
                      onClick={handleSync}
                      className="inline-flex items-center justify-center gap-2 rounded-xl bg-[#4338CA] px-4 py-2.5 text-xs font-bold text-white shadow-sm transition hover:bg-[#3730A3] disabled:opacity-50 dark:bg-[#4F46E5] dark:hover:bg-[#6366F1]"
                    >
                      {busy === "sync" ? (
                        <Loader2 className="h-4 w-4 animate-spin" />
                      ) : (
                        <Download className="h-3.5 w-3.5" />
                      )}
                      Sync {mode === "autoloader" ? "Autoloader" : mode === "elnino" ? "ElNino" : "WebKitty"}
                    </button>
                  </div>
                </div>
              </div>

              {/* Console Setup Guide */}
              <div className="rounded-xl border border-slate-200 bg-slate-50 p-3 dark:border-slate-800 dark:bg-[#0B1222]">
                <div className="flex items-center justify-between">
                  <span className="text-xs font-bold text-slate-800 dark:text-slate-200">
                    Console Setup Guide
                  </span>
                  <span className="inline-flex items-center gap-1 text-[11px] font-semibold text-emerald-700 dark:text-emerald-400">
                    <ShieldCheck className="h-3.5 w-3.5" />
                    Sony Update Blocking Active
                  </span>
                </div>
                <ol className="mt-1.5 space-y-1 text-[11px] leading-relaxed text-slate-600 dark:text-slate-400">
                  <li>1. On PS4/PS5: Settings → Network → Set Up Connection → Manual DNS.</li>
                  <li>
                    2. Primary DNS:{" "}
                    <code className="rounded bg-slate-200 px-1.5 py-0.5 font-mono font-semibold text-slate-900 dark:bg-slate-800 dark:text-cyan-300">
                      {lanIp.trim() || "<PC LAN IP>"}
                    </code>{" "}
                    · Secondary DNS:{" "}
                    <code className="rounded bg-slate-200 px-1.5 py-0.5 font-mono dark:bg-slate-800">
                      0.0.0.0
                    </code>
                  </li>
                  <li>3. Open Settings → User&apos;s Guide to launch the active exploit host.</li>
                </ol>
              </div>
            </section>

            {/* RIGHT: Console Payload Delivery + PS4 Helper (RPI) / PS5 Helper */}
            <section className="flex flex-col justify-between gap-4 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
              <div className="space-y-3.5">
                <div>
                  <div className="flex items-center gap-2">
                    <Rocket className="h-4 w-4 text-[#0E7490] dark:text-cyan-400" />
                    <h2 className="font-wordmark text-sm font-bold text-slate-900 dark:text-white">
                      Console Payload &amp; Helper Delivery
                    </h2>
                  </div>
                  <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
                    Push runtime-fetched utilities, official{" "}
                    <strong className="text-slate-800 dark:text-slate-200">PSPackForge Helpers</strong>{" "}
                    (including PS4 Helper w/ built-in RPI), or any local <code className="font-mono">.elf</code>/<code className="font-mono">.bin</code>.
                  </p>
                </div>

                {/* Console IP & Port */}
                <div className="grid grid-cols-3 gap-2.5">
                  <div className="col-span-2">
                    <label htmlFor="console-ip" className="mb-1 block text-xs font-semibold text-slate-700 dark:text-slate-300">
                      Console IP
                    </label>
                    <input
                      id="console-ip"
                      value={consoleIp}
                      onChange={(e) => setConsoleIp(e.target.value)}
                      placeholder="e.g. 192.168.1.50"
                      className="w-full rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 font-mono text-xs dark:border-slate-700 dark:bg-[#0A101E]"
                    />
                  </div>
                  <div>
                    <label htmlFor="payload-port" className="mb-1 block text-xs font-semibold text-slate-700 dark:text-slate-300">
                      Port
                    </label>
                    <input
                      id="payload-port"
                      value={payloadPort}
                      onChange={(e) => setPayloadPort(e.target.value)}
                      className="w-full rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 font-mono text-xs dark:border-slate-700 dark:bg-[#0A101E]"
                    />
                  </div>
                </div>

                {/* Transport Segmented Tabs */}
                <div>
                  <span className="mb-1.5 block text-[11px] font-bold tracking-wider text-slate-500 uppercase dark:text-slate-400">
                    Payload Transport
                  </span>
                  <div className="grid grid-cols-3 gap-1.5 rounded-xl bg-slate-100 p-1 dark:bg-[#0A101E]">
                    {(
                      [
                        ["elfldr", "elfldr :9021"],
                        ["binloader", "BinLoader :9090"],
                        ["payload_manager", "Payload Mgr :8084"],
                      ] as const
                    ).map(([id, label]) => (
                      <button
                        key={id}
                        type="button"
                        onClick={() => handleSendModeChange(id)}
                        className={`rounded-lg px-2 py-1.5 text-xs font-semibold transition ${
                          sendMode === id
                            ? "bg-[#0E7490] text-white shadow-sm dark:bg-[#06B6D4] dark:text-slate-950"
                            : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                        }`}
                      >
                        {label}
                      </button>
                    ))}
                  </div>
                </div>

                {/* Official PSPackForge Helper & Quick-Push Payloads */}
                <div className="space-y-2">
                  <span className="block text-[11px] font-bold tracking-wider text-slate-500 uppercase dark:text-slate-400">
                    {mode === "webkitty"
                      ? "PS4 Helper (RPI :12800) & WebKitty Quick-Push"
                      : "PS5 Helper & Upstream Quick-Push"}
                  </span>

                  <div className="flex flex-wrap gap-2">
                    {mode === "webkitty" ? (
                      <>
                        <button
                          type="button"
                          disabled={!canPush}
                          onClick={() =>
                            void runAction("ps4_helper", () =>
                              api.sendPs4Helper(consoleIp.trim(), ps4BinLoaderPort)
                            )
                          }
                          title="Fetch & push official PSPackForge-Helper-PS4.elf (:7773 + built-in yield-safe RPI :12800)"
                          className="inline-flex items-center gap-1.5 rounded-lg bg-[#0E7490] px-3 py-1.5 text-xs font-bold text-white transition hover:bg-[#155E75] disabled:opacity-45 dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
                        >
                          {busy === "ps4_helper" ? (
                            <Loader2 className="h-3.5 w-3.5 animate-spin" />
                          ) : (
                            <Package className="h-3.5 w-3.5" />
                          )}
                          Start PS4 Helper (:7773 + RPI)
                        </button>

                        <button
                          type="button"
                          disabled={!canPush}
                          onClick={() =>
                            void runAction("essential_bundle", () =>
                              api.sendWebkittyBin(
                                "essential_bundle",
                                consoleIp.trim(),
                                ps4BinLoaderPort
                              )
                            )
                          }
                          title="Push Disable Updates + PS4-Websrv + PS4 Helper (:7773 + RPI :12800) sequentially"
                          className="inline-flex items-center gap-1.5 rounded-lg bg-[#4338CA] px-3 py-1.5 text-xs font-bold text-white transition hover:bg-[#3730A3] disabled:opacity-45 dark:bg-[#4F46E5] dark:hover:bg-[#6366F1]"
                        >
                          {busy === "essential_bundle" ? (
                            <Loader2 className="h-3.5 w-3.5 animate-spin" />
                          ) : (
                            <Rocket className="h-3.5 w-3.5" />
                          )}
                          Push PS4 Essential Pack
                        </button>

                        <button
                          type="button"
                          disabled={!canPush}
                          onClick={() =>
                            void runAction("disable_updates", () =>
                              api.sendWebkittyBin(
                                "disable_updates",
                                consoleIp.trim(),
                                ps4BinLoaderPort
                              )
                            )
                          }
                          className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
                        >
                          Disable Updates
                        </button>

                        <button
                          type="button"
                          disabled={!canPush}
                          onClick={() =>
                            void runAction("ps4_websrv", () =>
                              api.sendWebkittyBin("ps4_websrv", consoleIp.trim(), ps4BinLoaderPort)
                            )
                          }
                          className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
                        >
                          PS4-Websrv
                        </button>
                      </>
                    ) : (
                      <>
                        <button
                          type="button"
                          disabled={!canPush}
                          onClick={() =>
                            void runAction("ps5_helper", () =>
                              api.sendPs5Helper(sendMode, consoleIp.trim(), parsedPayloadPort)
                            )
                          }
                          title="Fetch & push official PSPackForge-Helper.elf (:7773) for PS5"
                          className="inline-flex items-center gap-1.5 rounded-lg bg-[#0E7490] px-3 py-1.5 text-xs font-bold text-white transition hover:bg-[#155E75] disabled:opacity-45 dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
                        >
                          {busy === "ps5_helper" ? (
                            <Loader2 className="h-3.5 w-3.5 animate-spin" />
                          ) : (
                            <Package className="h-3.5 w-3.5" />
                          )}
                          Push PS5 Helper (:7773)
                        </button>

                        <button
                          type="button"
                          disabled={!canPush}
                          onClick={() =>
                            void runAction("zftpd", () =>
                              api.sendZftpd(sendMode, consoleIp.trim(), parsedPayloadPort)
                            )
                          }
                          className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
                        >
                          <Server className="h-3.5 w-3.5 text-indigo-500 dark:text-indigo-400" />
                          Push zftpd (PS5)
                        </button>

                        {mode === "elnino" && (
                          <button
                            type="button"
                            disabled={!canPush || !running || (status?.elninoFileCount ?? 0) === 0}
                            onClick={() =>
                              void runAction("elnino_installer", () =>
                                api.sendElNinoInstaller(
                                  sendMode,
                                  consoleIp.trim(),
                                  parsedPayloadPort
                                )
                              )
                            }
                            title={
                              !running
                                ? "Start the Jailbreak Host server first so the PS5 can fetch your synced BreadJS/elnino files over LAN"
                                : "Push clean-room PSPackForge-ElNino-Installer.elf to cache BreadJS/elnino offline and install the Media-tab tile (PSPF00014)"
                            }
                            className="inline-flex items-center gap-1.5 rounded-lg bg-[#4338CA] px-3 py-1.5 text-xs font-bold text-white transition hover:bg-[#3730A3] disabled:opacity-45 dark:bg-[#4F46E5] dark:hover:bg-[#6366F1]"
                          >
                            {busy === "elnino_installer" ? (
                              <Loader2 className="h-3.5 w-3.5 animate-spin" />
                            ) : (
                              <Download className="h-3.5 w-3.5" />
                            )}
                            Install ElNino Offline App
                          </button>
                        )}

                        {mode === "autoloader" && (
                          <button
                            type="button"
                            disabled={!canPush}
                            onClick={() =>
                              void runAction("installer", () =>
                                api.sendInstaller(sendMode, consoleIp.trim(), parsedPayloadPort)
                              )
                            }
                            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
                          >
                            WebKit Installer
                          </button>
                        )}
                      </>
                    )}

                    <button
                      type="button"
                      disabled={!canPush}
                      onClick={() =>
                        void runAction("nanodns", () =>
                          api.sendNanoDns(sendMode, consoleIp.trim(), parsedPayloadPort)
                        )
                      }
                      className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
                    >
                      <Server className="h-3.5 w-3.5 text-[#0E7490] dark:text-cyan-400" />
                      Push nanoDNS
                    </button>
                  </div>

                  {mode === "elnino" && (
                    <div className="flex items-start gap-3 rounded-lg border border-indigo-500/25 bg-indigo-500/5 px-3 py-2.5 text-[11px] leading-relaxed text-slate-700 dark:text-slate-300">
                      <img
                        src={elNinoOfflineIconUrl}
                        alt="ElNino Offline by BreadJS & PSPackForge"
                        className="mt-0.5 h-12 w-12 shrink-0 rounded-xl shadow-sm ring-1 ring-cyan-500/30"
                      />
                      <div className="min-w-0 flex-1 space-y-1.5">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <strong className="text-[#3730A3] dark:text-indigo-300">
                          ElNino Offline App (PS5 Media Tab · Title PSPF00014)
                        </strong>
                        {running && (
                          <button
                            type="button"
                            onClick={async () => {
                              const url = `http://${status?.lanIp || lanIp || "127.0.0.1"}:${status?.httpPort ?? 80}/offline/`;
                              await navigator.clipboard.writeText(url);
                              setCopiedOfflineUrl(true);
                              setToast({ ok: true, msg: `Copied ElNino offline URL (${url}) to clipboard.` });
                              setTimeout(() => setCopiedOfflineUrl(false), 1800);
                            }}
                            className="inline-flex items-center gap-1 rounded border border-indigo-500/30 bg-white/80 px-2 py-0.5 font-mono text-[10px] font-semibold text-[#3730A3] hover:bg-indigo-50 dark:bg-slate-900/70 dark:text-indigo-300 dark:hover:bg-slate-800"
                            title="Copy direct browser-cacheable AppCache URL on this PC"
                          >
                            {copiedOfflineUrl ? (
                              <Check className="h-3 w-3 text-emerald-500" />
                            ) : (
                              <Copy className="h-3 w-3" />
                            )}
                            {copiedOfflineUrl ? "Copied /offline/" : "Copy /offline/ URL"}
                          </button>
                        )}
                      </div>
                      <p>
                        Keep the Host running after your first ElNino User&apos;s Guide run, then
                        click <strong>Install ElNino Offline App</strong>. PSPackForge&apos;s
                        clean-room installer pulls your synced files over LAN, caches them on{" "}
                        <code className="font-mono">127.0.0.1:18183</code>, stages local{" "}
                        <code className="font-mono">payloads/*.elf</code> for offline{" "}
                        <code className="font-mono">file:/</code> launch, and adds{" "}
                        <strong>ElNino Offline</strong> to your PS5 <strong>Media</strong> tab.
                        Reboot once, then launch completely offline.
                      </p>
                      <p className="text-[10.5px] text-slate-600 dark:text-slate-400">
                        <strong>Attribution:</strong> Exploit chain by{" "}
                        <button
                          type="button"
                          onClick={() => void openExternal("https://github.com/BreadJS/elnino")}
                          className="font-semibold text-[#0E7490] hover:underline dark:text-cyan-400"
                        >
                          BreadJS/elnino
                        </button>{" "}
                        (BreadJS, Ascend &amp; GK1899 · GPL-3.0, runtime-fetched and never bundled).
                        PSPackForge provides only the clean-room offline cacher &amp; Media-tab
                        installer.
                      </p>
                      </div>
                    </div>
                  )}

                  {mode === "webkitty" && (
                    <p className="rounded-lg border border-cyan-500/25 bg-cyan-500/5 px-2.5 py-1.5 text-[11px] leading-relaxed text-slate-600 dark:text-slate-300">
                      <strong className="text-[#0E7490] dark:text-cyan-300">
                        PS4 Helper (:7773)
                      </strong>{" "}
                      includes a built-in <strong className="text-slate-800 dark:text-white">RPI (:12800)</strong>{" "}
                      server for instant remote PKG installation and automatically yields/falls back
                      to any existing RPI app or payload already running on <code className="font-mono">:12800</code>.
                    </p>
                  )}
                </div>
              </div>

              {/* Custom Payload Picker */}
              <div className="rounded-xl border border-dashed border-slate-300 bg-slate-50 p-3 dark:border-slate-700 dark:bg-[#0B1222]">
                <label htmlFor="custom-elf" className="mb-1.5 block text-xs font-semibold text-slate-700 dark:text-slate-300">
                  Custom Local Payload (.elf / .bin)
                </label>
                <div className="flex gap-2">
                  <input
                    id="custom-elf"
                    value={customPath}
                    onChange={(e) => setCustomPath(e.target.value)}
                    placeholder="/path/to/payload.elf"
                    className="flex-1 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs dark:border-slate-700 dark:bg-[#0A101E]"
                  />
                  <button
                    type="button"
                    onClick={() => void handleBrowsePayload()}
                    className="inline-flex items-center gap-1 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
                  >
                    <FolderOpen className="h-3.5 w-3.5" />
                    Browse
                  </button>
                  <button
                    type="button"
                    disabled={!canPush || !customPath.trim()}
                    onClick={() =>
                      void runAction("custom", () =>
                        api.sendCustomPayload(
                          sendMode,
                          consoleIp.trim(),
                          parsedPayloadPort,
                          customPath.trim()
                        )
                      )
                    }
                    className="rounded-lg bg-[#0E7490] px-3 py-1.5 text-xs font-bold text-white transition hover:bg-[#155E75] disabled:opacity-45 dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
                  >
                    Send
                  </button>
                </div>
              </div>
            </section>
          </div>

          {/* 3. Full-Width Obsidian Terminal Log */}
          <section className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
            <div className="mb-2.5 flex items-center justify-between">
              <div className="flex items-center gap-2">
                <Terminal className="h-4 w-4 text-[#0E7490] dark:text-cyan-400" />
                <h2 className="font-wordmark text-sm font-bold text-slate-900 dark:text-white">
                  Live Server &amp; DNS Activity
                </h2>
                <span className="rounded-full bg-slate-100 px-2 py-0.5 font-mono text-[11px] text-slate-600 dark:bg-slate-800 dark:text-slate-400">
                  {status?.logs.length ?? 0} events
                </span>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  disabled={!status?.logs.length}
                  onClick={async () => {
                    if (!status?.logs.length) return;
                    await navigator.clipboard.writeText(status.logs.join("\n"));
                    setToast({ ok: true, msg: "Copied server activity log to clipboard." });
                  }}
                  className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300"
                >
                  <Copy className="h-3 w-3" />
                  Copy
                </button>
                <button
                  type="button"
                  onClick={() =>
                    void runAction("clear", async () => {
                      const updated = await api.clearLogs();
                      setStatus(updated);
                      return "Activity log cleared.";
                    })
                  }
                  className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300"
                >
                  <Trash2 className="h-3 w-3" />
                  Clear
                </button>
              </div>
            </div>

            <div className="h-44 overflow-y-auto rounded-xl border border-slate-800 bg-[#050810] p-3 font-mono text-xs leading-relaxed">
              {!status?.logs.length ? (
                <div className="text-slate-500">
                  $ ready — sync an upstream exploit mode above and click Start Jailbreak Host.
                </div>
              ) : (
                status.logs.map((line, i) => {
                  const tone =
                    line.includes("NXDOMAIN") || line.includes("BLOCK")
                      ? "text-amber-400"
                      : line.includes("ERR") || line.includes("Failed")
                      ? "text-rose-400"
                      : line.includes("DNS") || line.includes("HTTP")
                      ? "text-sky-400"
                      : line.includes("PS4 Helper") || line.includes("PS5 Helper")
                      ? "text-emerald-400"
                      : "text-slate-300";
                  return (
                    <div key={`${i}-${line.slice(0, 16)}`} className={tone}>
                      {line}
                    </div>
                  );
                })
              )}
              <div ref={logEndRef} />
            </div>
          </section>
        </div>
      </main>

      {/* Branded Footer */}
      <footer className="flex shrink-0 flex-wrap items-center justify-between gap-2 border-t border-slate-200 bg-white px-5 py-2.5 text-[11px] text-slate-600 dark:border-slate-800 dark:bg-[#0F172A] dark:text-slate-400">
        <span>{meta.copyrightNotice}</span>
        <div className="flex items-center gap-2.5">
          <span className="text-slate-500">PolyForm Noncommercial 1.0.0 (Source-Available)</span>
          <span>·</span>
          <button type="button" onClick={() => void openExternal(meta.homepageUrl)} className="font-medium text-[#0E7490] hover:underline dark:text-cyan-400">
            pspackforge.com
          </button>
          <span>·</span>
          <button type="button" onClick={() => void openExternal(meta.payloadsUrl)} className="font-medium text-[#0E7490] hover:underline dark:text-cyan-400">
            payloads.pspackforge.com
          </button>
          <span>·</span>
          <button type="button" onClick={() => void openExternal(meta.companyUrl)} className="font-medium text-[#0E7490] hover:underline dark:text-cyan-400">
            enyutech.com
          </button>
        </div>
      </footer>

      {/* What's New / Changelog Modal */}
      <ChangelogModal
        open={showChangelog}
        version={meta.version}
        autoTriggered={changelogAuto}
        onClose={() => setShowChangelog(false)}
      />

      {/* About, Updates & License Modal */}
      {showAbout && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
          onClick={() => setShowAbout(false)}
        >
          <div
            role="dialog"
            aria-modal="true"
            aria-labelledby="about-modal-title"
            className="w-full max-w-lg rounded-2xl border border-slate-200 bg-white p-5 shadow-2xl dark:border-slate-700 dark:bg-[#0F172A]"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-3.5">
                <BrandEmblem className="h-14 w-14 shrink-0" />
                <div>
                  <h2 id="about-modal-title" className="font-wordmark text-lg font-bold text-slate-900 dark:text-white">
                    {meta.appName} v{meta.version}
                  </h2>
                  <p className="text-xs font-semibold text-[#0E7490] dark:text-cyan-400">
                    Published by Enyutech LLC · Author: David Rodriguez
                  </p>
                  <p className="mt-0.5 font-mono text-[11px] text-slate-500">
                    Build {meta.buildHash} ({meta.buildDate})
                  </p>
                </div>
              </div>
              <button
                type="button"
                onClick={() => setShowAbout(false)}
                aria-label="Close modal"
                className="rounded-lg p-1 text-slate-500 hover:bg-slate-100 dark:hover:bg-slate-800"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            {/* Software Updates Panel */}
            <div className="mt-4 rounded-xl border border-slate-200 bg-slate-50 p-3.5 dark:border-slate-800 dark:bg-[#0B1222]">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                  <div className="text-xs font-bold text-slate-900 dark:text-white">
                    Software Updates
                  </div>
                  <div className="text-[11px] text-slate-600 dark:text-slate-400">
                    {updateState.kind === "checking"
                      ? "Checking for signed updates..."
                      : updateState.kind === "available"
                      ? `Version v${updateState.version} is ready to install.`
                      : updateState.kind === "downloading"
                      ? `Downloading v${updateState.version}${updateState.pct !== undefined ? ` (${updateState.pct}%)` : "..."}`
                      : updateState.kind === "up_to_date"
                      ? "You're running the latest version."
                      : updateState.kind === "error"
                      ? updateState.message
                      : "Signed automatic updates via pspackforge.com"}
                  </div>
                </div>
                <div className="flex items-center gap-2">
                  {updateState.kind === "available" ? (
                    <button
                      type="button"
                      onClick={() => void installPendingUpdate()}
                      className="inline-flex items-center gap-1.5 rounded-lg bg-[#0E7490] px-3 py-1.5 text-xs font-bold text-white hover:bg-[#155E75] dark:bg-[#06B6D4] dark:text-slate-950"
                    >
                      <Download className="h-3.5 w-3.5" />
                      Install v{updateState.version}
                    </button>
                  ) : (
                    <button
                      type="button"
                      disabled={updateState.kind === "checking" || updateState.kind === "downloading"}
                      onClick={() => void checkForUpdates(false)}
                      className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-semibold text-slate-800 hover:bg-slate-100 disabled:opacity-50 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
                    >
                      {updateState.kind === "checking" ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <RefreshCw className="h-3.5 w-3.5" />
                      )}
                      Check for Updates
                    </button>
                  )}
                </div>
              </div>

              <div className="mt-2.5 flex items-center justify-between border-t border-slate-200 pt-2.5 dark:border-slate-800">
                <label className="inline-flex cursor-pointer items-center gap-2 text-xs text-slate-700 dark:text-slate-300">
                  <input
                    type="checkbox"
                    checked={autoCheckUpdates}
                    onChange={(e) => setAutoCheckUpdates(e.target.checked)}
                    className="h-3.5 w-3.5 rounded accent-[#0E7490] dark:accent-[#06B6D4]"
                  />
                  Automatically check for updates on launch
                </label>
                <button
                  type="button"
                  onClick={() => {
                    setShowAbout(false);
                    setChangelogAuto(false);
                    setShowChangelog(true);
                  }}
                  className="inline-flex items-center gap-1 text-xs font-semibold text-[#0E7490] hover:underline dark:text-cyan-400"
                >
                  <Sparkles className="h-3.5 w-3.5" />
                  View Changelog
                </button>
              </div>
            </div>

            <div className="mt-4 space-y-2 border-t border-slate-200 pt-3.5 text-xs text-slate-600 dark:border-slate-800 dark:text-slate-300">
              <p>{meta.copyrightNotice}</p>
              <p>{meta.licenseSummary}</p>
              <p className="text-[11px] text-slate-600 dark:text-slate-400">
                <strong>Upstream Exploit Hosts (Runtime-Fetched Only):</strong>{" "}
                <button
                  type="button"
                  onClick={() => void openExternal("https://github.com/BreadJS/elnino")}
                  className="font-semibold text-[#0E7490] hover:underline dark:text-cyan-400"
                >
                  BreadJS/elnino
                </button>{" "}
                (GPL-3.0 — exploit chain cached offline by PSPackForge&apos;s clean-room installer),{" "}
                <button
                  type="button"
                  onClick={() =>
                    void openExternal("https://github.com/itsPLK/ps5-webkit-autoloader")
                  }
                  className="font-semibold text-[#0E7490] hover:underline dark:text-cyan-400"
                >
                  itsPLK/ps5-webkit-autoloader
                </button>{" "}
                (GPL-3.0),{" "}
                <button
                  type="button"
                  onClick={() => void openExternal("https://github.com/ArabPixel/WebKitty")}
                  className="font-semibold text-[#0E7490] hover:underline dark:text-cyan-400"
                >
                  ArabPixel/WebKitty
                </button>
                , drakmor/nanoDNS, and seregonwar/zftpd.
              </p>
              <p className="text-[11px] text-slate-500 dark:text-slate-400">
                Trademarks: &ldquo;PSPackForge&rdquo;, pspackforge.com, payloads.pspackforge.com,
                &ldquo;Enyutech&rdquo;, and the PSPackForge icons/artwork are trademarks of Enyutech
                LLC. No trademark license is granted by the PolyForm Noncommercial License 1.0.0.
              </p>
            </div>

            <div className="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-3.5 dark:border-slate-800">
              <div className="flex items-center gap-3 text-xs">
                <button type="button" onClick={() => void openExternal(meta.homepageUrl)} className="font-semibold text-[#0E7490] hover:underline dark:text-cyan-400">
                  pspackforge.com
                </button>
                <button type="button" onClick={() => void openExternal(meta.payloadsUrl)} className="font-semibold text-[#0E7490] hover:underline dark:text-cyan-400">
                  payloads.pspackforge.com
                </button>
                <button type="button" onClick={() => void openExternal(meta.companyUrl)} className="font-semibold text-[#0E7490] hover:underline dark:text-cyan-400">
                  enyutech.com
                </button>
              </div>
              <button
                type="button"
                onClick={() => setShowAbout(false)}
                className="rounded-lg bg-[#0E7490] px-4 py-1.5 text-xs font-bold text-white hover:bg-[#155E75] dark:bg-[#06B6D4] dark:text-slate-950"
              >
                Close
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
