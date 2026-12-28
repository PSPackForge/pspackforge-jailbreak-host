// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import {
  ArrowLeft,
  ArrowRight,
  ArrowUpCircle,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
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
  RotateCw,
  Server,
  ShieldCheck,
  Sliders,
  Sparkles,
  Square,
  Sun,
  Terminal,
  Trash2,
  Wifi,
  X,
} from "lucide-react";
import * as api from "./api";
import type {
  AppMeta,
  HostMode,
  JailbreakHostStatus,
  ProvisionPs5Options,
  ProvisionPs5Result,
} from "./api";
import { BrandEmblem } from "./BrandEmblem";
import { ChangelogModal } from "./ChangelogModal";
import elNinoOfflineIconUrl from "./assets/elnino-offline-icon.svg";

type SendMode = "elfldr" | "binloader" | "payload_manager";
type ThemePreference = "system" | "light" | "dark";
type ProvisionPreset = "recommended" | "minimal" | "custom";

function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return "";
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatFwRange(fws?: string[]): string {
  if (!fws || fws.length === 0) return "";
  if (fws.length === 1) return fws[0];
  return `${fws[0]}–${fws[fws.length - 1]}`;
}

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
  const [logExpanded, setLogExpanded] = useState(false);
  const [wizardStep, setWizardStep] = useState<1 | 2 | 3>(1);
  const [showPorts, setShowPorts] = useState(false);
  const [showCustomSender, setShowCustomSender] = useState(false);
  const [provisionPreset, setProvisionPreset] = useState<ProvisionPreset>("recommended");
  const [provisionResult, setProvisionResult] = useState<ProvisionPs5Result | null>(null);
  const [customOpts, setCustomOpts] = useState({
    addPspackforgeMirror: true,
    installOfflineInstaller: true,
    installNexhen: true,
    installElfldr: false,
    installKstuffNg: false,
    installKlogsrv: false,
    installZftpd: true,
    installNanodns: true,
    nanodnsIpv6Guard: true,
    installHelper: true,
    installSyncClock: false,
    installDddBypass: true,
    installNpFakeSignin: true,
    installShadowmountplus: true,
    installDiscordNg: true,
    enableAutoloadAtBoot: true,
  });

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
    setWizardStep(1);
    setProvisionResult(null);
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

  const handleClearAssets = () => {
    if (running || busy) return;
    void runAction("clear_assets", async () => {
      const updated = await api.clearAssets(mode);
      setStatus(updated);
      return `Cleared locally synced ${mode.toUpperCase()} files.`;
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
      setLogExpanded(true);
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

  const activeTargetIp = consoleIp.trim() || status?.detectedClientIp || "";

  const persistConsoleIp = async (ip: string) => {
    if (!status) return;
    const trimmed = ip.trim();
    if (trimmed === status.config.consoleIp) return;
    try {
      const updated = await api.setConfig({ ...status.config, consoleIp: trimmed });
      setStatus(updated);
    } catch {
      // non-fatal
    }
  };

  const handleProbePs5 = () => {
    void runAction("probe", async () => {
      if (consoleIp.trim()) await persistConsoleIp(consoleIp);
      const updated = await api.probePs5(activeTargetIp || undefined, 8084);
      setStatus(updated);
      if (updated.payloadManagerOnline) {
        return `Payload Manager (:8084) is online on ${activeTargetIp || updated.detectedClientIp || "PS5"}.`;
      }
      if (updated.preRebootHelperOnline) {
        return `PSPackForge Helper (:7773) is online on ${activeTargetIp || updated.detectedClientIp || "PS5"}.`;
      }
      return `PS5 (${activeTargetIp || "no IP"}) not responding on :8084 yet. Launch the jailbreak app on your PS5 first.`;
    });
  };

  const handleRebootPs5 = () => {
    void runAction("reboot", async () => {
      const msg = await api.rebootPs5(activeTargetIp || undefined);
      return msg;
    });
  };

  const handleProvisionPs5 = () => {
    if (mode !== "autoloader" && mode !== "elnino") return;
    if (!activeTargetIp) {
      setToast({ ok: false, msg: "Enter your PS5 IP address (or connect your PS5 via DNS) first." });
      return;
    }
    const isRecommended = provisionPreset === "recommended";
    const isMinimal = provisionPreset === "minimal";
    const installOffline = isRecommended || isMinimal ? true : customOpts.installOfflineInstaller;
    const opts: ProvisionPs5Options = {
      host: activeTargetIp,
      port: 8084,
      hostMode: mode,
      preset: provisionPreset,
      addPspackforgeMirror: isRecommended || isMinimal ? true : customOpts.addPspackforgeMirror,
      installAutoloaderInstaller: mode === "autoloader" ? installOffline : false,
      installElninoOfflineInstaller: mode === "elnino" ? installOffline : false,
      installNexhen: isRecommended ? true : isMinimal ? false : customOpts.installNexhen,
      installElfldr: isRecommended ? false : isMinimal ? true : customOpts.installElfldr,
      installKstuffNg: isRecommended ? false : isMinimal ? true : customOpts.installKstuffNg,
      installKlogsrv: isRecommended ? false : isMinimal ? true : customOpts.installKlogsrv,
      installZftpd: isRecommended || isMinimal ? true : customOpts.installZftpd,
      installNanodns: isRecommended ? true : isMinimal ? false : customOpts.installNanodns,
      nanodnsIpv6Guard: isRecommended ? true : isMinimal ? false : customOpts.nanodnsIpv6Guard,
      installHelper: isRecommended || isMinimal ? true : customOpts.installHelper,
      installSyncClock: isRecommended ? false : isMinimal ? true : customOpts.installSyncClock,
      installDddBypass: isRecommended || isMinimal ? true : customOpts.installDddBypass,
      installNpFakeSignin: isRecommended ? true : isMinimal ? false : customOpts.installNpFakeSignin,
      installShadowmountplus: isRecommended ? true : isMinimal ? false : customOpts.installShadowmountplus,
      installDiscordNg: isRecommended ? true : isMinimal ? false : customOpts.installDiscordNg,
      enableAutoloadAtBoot: isRecommended || isMinimal ? true : customOpts.enableAutoloadAtBoot,
    };

    setProvisionResult(null);
    void runAction("provision", async () => {
      if (consoleIp.trim()) await persistConsoleIp(consoleIp);
      const res = await api.provisionPs5(opts);
      setProvisionResult(res);
      setWizardStep(3);
      return `Provisioned ${res.host}: ${res.completedSteps.length} completed, ${res.warnings.length} warnings.`;
    });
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

  const canPush = !busy && activeTargetIp.length > 0;
  const parsedPayloadPort = Number.parseInt(payloadPort, 10) || (mode === "webkitty" ? 9090 : 9021);
  const ps4BinLoaderPort = mode === "webkitty" ? parsedPayloadPort : 9090;

  const autoloaderFw = formatFwRange(status?.autoloaderSupportedFirmwares);
  const elninoFw = formatFwRange(status?.elninoSupportedFirmwares);
  const webkittyFw = formatFwRange(status?.webkittySupportedFirmwares);

  const modeCards: Array<{
    id: HostMode;
    title: string;
    fw: string;
    repo: string;
    files: number;
    sizeBytes: number;
  }> = [
    {
      id: "autoloader",
      title: "WebKit Autoloader",
      fw: autoloaderFw ? `PS5 ${autoloaderFw}` : "PS5",
      repo: "itsPLK/ps5-webkit-autoloader",
      files: status?.wwwFileCount ?? 0,
      sizeBytes: status?.autoloaderSizeBytes ?? 0,
    },
    {
      id: "elnino",
      title: "ElNino",
      fw: elninoFw ? `PS5 ${elninoFw}` : "PS5",
      repo: "BreadJS/elnino",
      files: status?.elninoFileCount ?? 0,
      sizeBytes: status?.elninoSizeBytes ?? 0,
    },
    {
      id: "webkitty",
      title: "WebKitty",
      fw: webkittyFw ? `PS4 ${webkittyFw}` : "PS4",
      repo: "ArabPixel/WebKitty",
      files: status?.webkittyFileCount ?? 0,
      sizeBytes: status?.webkittySizeBytes ?? 0,
    },
  ];

  const activeModeCard = modeCards.find((c) => c.id === mode) ?? modeCards[0];
  const isPs5Wizard = mode === "autoloader" || mode === "elnino";
  const pmOnline = Boolean(status?.payloadManagerOnline);
  const preRebootHelperOnline = Boolean(status?.preRebootHelperOnline);
  const installerServed = Boolean(status?.installerElfServed);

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

          {/* 2. PS5 3-Step Guided Wizard (WebKit Autoloader & ElNino) OR PS4 WebKitty 2-Column Dashboard */}
          {isPs5Wizard ? (
            <div className="mx-auto flex w-full max-w-4xl flex-col gap-4">
              {/* Top Action Strip: Sync / Clear / Start-Stop */}
              <div className="flex flex-wrap items-center justify-between gap-2.5 rounded-2xl border border-slate-200 bg-white px-4 py-3 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
                <div className="flex flex-wrap items-center gap-2 text-xs">
                  <span
                    className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 font-semibold ${
                      running
                        ? "border-emerald-500/40 bg-emerald-500/15 text-emerald-700 dark:text-emerald-300"
                        : "border-slate-300 bg-slate-100 text-slate-600 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-400"
                    }`}
                  >
                    <span
                      className={`h-1.5 w-1.5 rounded-full ${
                        running ? "animate-pulse bg-emerald-500" : "bg-slate-400"
                      }`}
                    />
                    {running
                      ? `Running on ${status?.lanIp || lanIp} (DNS :${status?.dnsPort ?? dnsPort}, HTTP :${status?.httpPort ?? httpPort}, HTTPS :${status?.httpsPort ?? httpsPort})`
                      : "Server Stopped"}
                  </span>
                  <span className="inline-flex items-center gap-1 rounded-full border border-slate-200 bg-slate-50 px-2.5 py-1 text-[11px] font-medium text-slate-600 dark:border-slate-700 dark:bg-slate-800/70 dark:text-slate-300">
                    <ShieldCheck className="h-3.5 w-3.5 text-emerald-600 dark:text-emerald-400" />
                    Protected Internet Access
                  </span>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                  <button
                    type="button"
                    disabled={!!busy}
                    onClick={handleSync}
                    className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-slate-50 px-3 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
                  >
                    {busy === "sync" ? (
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    ) : (
                      <Download className="h-3.5 w-3.5" />
                    )}
                    Sync {mode === "elnino" ? "ElNino" : "Autoloader"}
                  </button>

                  {activeModeCard.files > 0 && (
                    <button
                      type="button"
                      disabled={running || !!busy}
                      onClick={handleClearAssets}
                      title={
                        running
                          ? "Stop the Jailbreak Host before clearing synced files"
                          : `Remove locally synced ${activeModeCard.title} files to free disk space`
                      }
                      className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-slate-50 px-3 py-1.5 text-xs font-semibold text-slate-700 transition hover:border-rose-400 hover:text-rose-700 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200 dark:hover:border-rose-500/60 dark:hover:text-rose-300"
                    >
                      {busy === "clear_assets" ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <Trash2 className="h-3.5 w-3.5" />
                      )}
                      Clear
                      {activeModeCard.sizeBytes > 0 && (
                        <span className="font-mono text-[10px] opacity-80">
                          ({formatBytes(activeModeCard.sizeBytes)})
                        </span>
                      )}
                    </button>
                  )}

                  <button
                    type="button"
                    disabled={!!busy}
                    onClick={handleStartStop}
                    className={`inline-flex items-center gap-1.5 rounded-xl px-4 py-1.5 text-xs font-bold shadow-sm transition disabled:opacity-50 ${
                      running
                        ? "bg-rose-600 text-white hover:bg-rose-700"
                        : "bg-[#0E7490] text-white hover:bg-[#155E75] dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
                    }`}
                  >
                    {busy === "start" || busy === "stop" ? (
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    ) : running ? (
                      <Square className="h-3.5 w-3.5" />
                    ) : (
                      <Play className="h-3.5 w-3.5" />
                    )}
                    {running ? "Stop Server" : "Start Server"}
                  </button>
                </div>
              </div>

              {/* Stepper Header */}
              <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-200 bg-white px-5 py-3 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
                <div className="flex items-center gap-2 sm:gap-4">
                  {(
                    [
                      [1, "Host"],
                      [2, "Provision"],
                      [3, "Done"],
                    ] as const
                  ).map(([stepNum, label], idx) => {
                    const active = wizardStep === stepNum;
                    const completed = wizardStep > stepNum;
                    const clickable =
                      stepNum === 1 ||
                      (stepNum === 2 && (pmOnline || wizardStep >= 2)) ||
                      (stepNum === 3 && Boolean(provisionResult));
                    return (
                      <div key={stepNum} className="flex items-center gap-2 sm:gap-4">
                        <button
                          type="button"
                          disabled={!clickable}
                          onClick={() => clickable && setWizardStep(stepNum)}
                          className={`inline-flex items-center gap-2 text-xs font-semibold transition ${
                            active
                              ? "text-slate-900 dark:text-white"
                              : completed
                              ? "text-emerald-700 dark:text-emerald-400"
                              : "text-slate-400 dark:text-slate-500"
                          } ${clickable ? "cursor-pointer" : "cursor-default"}`}
                        >
                          <span
                            className={`inline-flex h-6 w-6 items-center justify-center rounded-full text-[11px] font-bold ${
                              active
                                ? "bg-[#0E7490] text-white dark:bg-[#06B6D4] dark:text-slate-950"
                                : completed
                                ? "bg-emerald-500/20 text-emerald-700 dark:text-emerald-300"
                                : "border border-slate-300 bg-slate-100 text-slate-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-400"
                            }`}
                          >
                            {completed ? <Check className="h-3.5 w-3.5" /> : stepNum}
                          </span>
                          <span>{label}</span>
                        </button>
                        {idx < 2 && (
                          <div className="h-[1px] w-6 bg-slate-200 sm:w-10 dark:bg-slate-700" />
                        )}
                      </div>
                    );
                  })}
                </div>

                <span
                  className={`inline-flex items-center gap-1.5 text-xs font-semibold ${
                    pmOnline
                      ? "text-emerald-700 dark:text-emerald-400"
                      : "text-amber-600 dark:text-amber-400"
                  }`}
                >
                  <span
                    className={`h-2 w-2 rounded-full ${
                      pmOnline ? "bg-emerald-500" : "animate-pulse bg-amber-400"
                    }`}
                  />
                  {pmOnline ? "Payload Manager (:8084) Ready" : "Listening for PS5 (:8084)"}
                </span>
              </div>

              {/* STEP 1: Connect Your PS5 */}
              {wizardStep === 1 && (
                <section className="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
                  <h2 className="font-wordmark text-base font-bold text-slate-900 dark:text-white">
                    Connect Your PS5
                  </h2>
                  <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
                    {activeModeCard.fw} · Blocks Sony updates while keeping Payload Manager mirrors
                    online.
                  </p>

                  {/* Primary DNS Hero Card */}
                  <div className="mt-4 rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-[#0B1222]">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                      <div>
                        <div className="text-[11px] font-semibold text-slate-500 dark:text-slate-400">
                          PS5 Primary DNS
                        </div>
                        <div className="mt-0.5 flex flex-wrap items-baseline gap-2.5">
                          <span className="font-mono text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
                            {lanIp.trim() || "192.168.1.10"}
                          </span>
                          <span className="font-mono text-xs text-slate-500 dark:text-slate-400">
                            Secondary: 0.0.0.0
                          </span>
                        </div>
                      </div>

                      <div className="flex items-center gap-2">
                        <button
                          type="button"
                          onClick={() => void handleCopyIp()}
                          className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-semibold text-slate-700 transition hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
                        >
                          {copiedIp ? (
                            <Check className="h-3.5 w-3.5 text-emerald-500" />
                          ) : (
                            <Copy className="h-3.5 w-3.5" />
                          )}
                          Copy IP
                        </button>
                        <button
                          type="button"
                          onClick={() => setShowPorts((v) => !v)}
                          className="inline-flex items-center gap-1 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs text-slate-600 transition hover:border-cyan-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300"
                        >
                          <Sliders className="h-3 w-3" />
                          Ports ({dnsPort}/{httpPort}/{httpsPort})
                        </button>
                      </div>
                    </div>

                    {showPorts && (
                      <div className="mt-3 grid grid-cols-1 gap-2.5 border-t border-slate-200 pt-3 sm:grid-cols-4 dark:border-slate-800">
                        <div>
                          <label htmlFor="lan-ip" className="mb-1 block text-[11px] font-medium text-slate-600 dark:text-slate-400">
                            PC LAN IP
                          </label>
                          <input
                            id="lan-ip"
                            value={lanIp}
                            disabled={running}
                            onChange={(e) => setLanIp(e.target.value)}
                            className="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E]"
                          />
                        </div>
                        <div>
                          <label htmlFor="dns-port" className="mb-1 block text-[11px] font-medium text-slate-600 dark:text-slate-400">
                            DNS (UDP)
                          </label>
                          <input
                            id="dns-port"
                            value={dnsPort}
                            disabled={running}
                            onChange={(e) => setDnsPort(e.target.value)}
                            className="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E]"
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
                            className="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E]"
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
                            className="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs disabled:opacity-60 dark:border-slate-700 dark:bg-[#0A101E]"
                          />
                        </div>
                      </div>
                    )}
                  </div>

                  {/* 3 Clean Numbered Steps */}
                  <ol className="mt-5 space-y-3 text-xs leading-relaxed text-slate-700 dark:text-slate-300">
                    <li className="flex items-start gap-3">
                      <span
                        className={`mt-0.5 inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[11px] font-bold ${
                          running
                            ? "bg-emerald-500/20 text-emerald-700 dark:text-emerald-300"
                            : "bg-slate-200 text-slate-600 dark:bg-slate-800 dark:text-slate-400"
                        }`}
                      >
                        {running ? <Check className="h-3 w-3" /> : "1"}
                      </span>
                      <span>
                        <strong className="text-slate-900 dark:text-white">
                          Start the server &amp; set DNS.
                        </strong>{" "}
                        Click <strong>Sync</strong> and <strong>Start Server</strong> above, then
                        set your PS5&apos;s Primary DNS to{" "}
                        <code className="font-mono font-semibold text-[#0E7490] dark:text-cyan-400">
                          {lanIp.trim() || "<PC LAN IP>"}
                        </code>{" "}
                        in <em>Settings → Network → Advanced Settings</em>.
                      </span>
                    </li>

                    <li className="flex items-start gap-3">
                      <span
                        className={`mt-0.5 inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[11px] font-bold ${
                          installerServed || pmOnline
                            ? "bg-emerald-500/20 text-emerald-700 dark:text-emerald-300"
                            : "bg-slate-200 text-slate-600 dark:bg-slate-800 dark:text-slate-400"
                        }`}
                      >
                        {installerServed || pmOnline ? <Check className="h-3 w-3" /> : "2"}
                      </span>
                      <span>
                        <strong className="text-slate-900 dark:text-white">
                          {mode === "elnino"
                            ? "Run ElNino via User's Guide."
                            : "Install & restart PS5."}
                        </strong>{" "}
                        {mode === "elnino"
                          ? "Open Settings → User's Guide on your PS5 to run BreadJS/elnino and auto-start Payload Manager (:8084)."
                          : "Open Settings → User's Guide on your PS5 to install WebKit Autoloader, then restart your console."}
                      </span>
                    </li>

                    <li className="flex items-start gap-3">
                      <span
                        className={`mt-0.5 inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[11px] font-bold ${
                          pmOnline
                            ? "bg-emerald-500/20 text-emerald-700 dark:text-emerald-300"
                            : "bg-slate-200 text-slate-600 dark:bg-slate-800 dark:text-slate-400"
                        }`}
                      >
                        {pmOnline ? <Check className="h-3 w-3" /> : "3"}
                      </span>
                      <span>
                        <strong className="text-slate-900 dark:text-white">
                          {mode === "elnino"
                            ? "Wait for Payload Manager (:8084)."
                            : "Launch WebKit Autoloader."}
                        </strong>{" "}
                        {mode === "elnino"
                          ? "Continue unlocks automatically as soon as Payload Manager (:8084) comes online."
                          : "After rebooting, open the WebKit Autoloader app on your PS5 homescreen. Continue unlocks automatically once Payload Manager (:8084) is online."}
                      </span>
                    </li>
                  </ol>

                  {/* Pre-Reboot Helper Restart Banner (if detected before reboot) */}
                  {preRebootHelperOnline && !pmOnline && (
                    <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-emerald-500/35 bg-emerald-500/10 px-4 py-3 text-xs text-emerald-900 dark:text-emerald-200">
                      <span>
                        <strong>Initial install ready!</strong> PSPackForge Helper (:7773) is active
                        — you can reboot your PS5 remotely right now.
                      </span>
                      <button
                        type="button"
                        disabled={!!busy || !activeTargetIp}
                        onClick={handleRebootPs5}
                        className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-bold text-white hover:bg-emerald-700 disabled:opacity-45"
                      >
                        {busy === "reboot" ? (
                          <Loader2 className="h-3.5 w-3.5 animate-spin" />
                        ) : (
                          <RotateCw className="h-3.5 w-3.5" />
                        )}
                        Restart PS5
                      </button>
                    </div>
                  )}

                  {/* ElNino Offline AppCache URL callout when running */}
                  {mode === "elnino" && running && (
                    <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-indigo-500/25 bg-indigo-500/5 px-3.5 py-2.5 text-[11px] text-slate-700 dark:text-slate-300">
                      <div className="flex items-center gap-2.5">
                        <img
                          src={elNinoOfflineIconUrl}
                          alt="ElNino Offline"
                          className="h-8 w-8 shrink-0 rounded-lg ring-1 ring-cyan-500/30"
                        />
                        <span>
                          <strong>ElNino Offline (PSPF00014 · 127.0.0.1:17773)</strong> installs
                          automatically in Step 2, or open{" "}
                          <code className="font-mono">/offline/</code> directly.
                        </span>
                      </div>
                      <button
                        type="button"
                        onClick={async () => {
                          const url = `http://${status?.lanIp || lanIp || "127.0.0.1"}:${status?.httpPort ?? 80}/offline/`;
                          await navigator.clipboard.writeText(url);
                          setCopiedOfflineUrl(true);
                          setToast({ ok: true, msg: `Copied ElNino offline URL (${url}) to clipboard.` });
                          setTimeout(() => setCopiedOfflineUrl(false), 1800);
                        }}
                        className="inline-flex items-center gap-1 rounded-lg border border-indigo-500/30 bg-white/80 px-2.5 py-1 font-mono text-[10.5px] font-semibold text-[#3730A3] hover:bg-indigo-50 dark:bg-slate-900/70 dark:text-indigo-300"
                      >
                        {copiedOfflineUrl ? (
                          <Check className="h-3 w-3 text-emerald-500" />
                        ) : (
                          <Copy className="h-3 w-3" />
                        )}
                        {copiedOfflineUrl ? "Copied /offline/" : "Copy /offline/ URL"}
                      </button>
                    </div>
                  )}

                  {/* Bottom Step 1 Footer: PS5 IP + Check PS5 + Continue */}
                  <div className="mt-5 flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 pt-4 dark:border-slate-800">
                    <div className="flex flex-wrap items-center gap-2">
                      <label htmlFor="ps5-ip-step1" className="text-xs font-semibold text-slate-600 dark:text-slate-400">
                        PS5 IP:
                      </label>
                      <input
                        id="ps5-ip-step1"
                        value={consoleIp}
                        onChange={(e) => setConsoleIp(e.target.value)}
                        onBlur={() => void persistConsoleIp(consoleIp)}
                        placeholder={status?.detectedClientIp ? `Auto: ${status.detectedClientIp}` : "e.g. 192.168.0.144"}
                        className="w-40 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 font-mono text-xs text-slate-900 dark:border-slate-700 dark:bg-[#0A101E] dark:text-slate-100"
                      />
                      <button
                        type="button"
                        disabled={!!busy}
                        onClick={handleProbePs5}
                        className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-700 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
                      >
                        {busy === "probe" ? (
                          <Loader2 className="h-3.5 w-3.5 animate-spin" />
                        ) : (
                          <RefreshCw className="h-3.5 w-3.5" />
                        )}
                        Check PS5
                      </button>
                    </div>

                    <button
                      type="button"
                      disabled={!pmOnline}
                      onClick={() => setWizardStep(2)}
                      className="inline-flex items-center gap-2 rounded-xl bg-[#0E7490] px-4 py-2 text-xs font-bold text-white shadow-sm transition hover:bg-[#155E75] disabled:cursor-not-allowed disabled:opacity-45 dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
                    >
                      {pmOnline ? "Continue to Provision" : "Waiting for PS5..."}
                      <ArrowRight className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </section>
              )}

              {/* STEP 2: Provision Payloads */}
              {wizardStep === 2 && (
                <section className="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div>
                      <h2 className="font-wordmark text-base font-bold text-slate-900 dark:text-white">
                        Provision Your PS5
                      </h2>
                      <p className="mt-0.5 text-xs text-slate-600 dark:text-slate-400">
                        Target:{" "}
                        <code className="font-mono font-semibold text-slate-900 dark:text-slate-100">
                          {activeTargetIp || "Not set"}:8084
                        </code>{" "}
                        · Installs directly from{" "}
                        <code className="font-mono">payloads.pspackforge.com</code> &amp; configures
                        Load at Boot.
                      </p>
                    </div>
                  </div>

                  {/* Preset Cards */}
                  <div className="mt-4 grid grid-cols-1 gap-2.5 md:grid-cols-3">
                    {(
                      [
                        {
                          id: "recommended" as const,
                          title: "Recommended",
                          badge: "nexHEN",
                          desc: `PSPackForge Mirror, ${mode === "elnino" ? "ElNino Offline (PSPF00014)" : "WebKit Autoloader"}, nexHEN (auto-cleans standalone kstuff/elfldr/klogsrv) + 3s delay, Helper, zftpd, nanoDNS (IPv6 guard), ddd-bypass, NP Fake Signin, ShadowMountPlus, Discord-NG.`,
                        },
                        {
                          id: "minimal" as const,
                          title: "Minimal / Core",
                          badge: mode === "elnino" ? "kstuff-14xx" : "kstuff-ng",
                          desc: `PSPackForge Mirror, ${mode === "elnino" ? "ElNino Offline" : "WebKit Autoloader"}, elfldr, zftpd, ${mode === "elnino" ? "kstuff-ng-14xx" : "kstuff-ng"} + 3s delay, klogsrv, Helper, sync-clock-auto, ddd-bypass.`,
                        },
                        {
                          id: "custom" as const,
                          title: "Custom",
                          badge: "Manual",
                          desc: "Pick individual payloads, mirror registration, IPv6 leak guard, and Load at Boot order.",
                        },
                      ] as const
                    ).map((p) => {
                      const selected = provisionPreset === p.id;
                      return (
                        <button
                          key={p.id}
                          type="button"
                          disabled={!!busy}
                          onClick={() => setProvisionPreset(p.id)}
                          className={`flex flex-col rounded-xl border p-3.5 text-left transition ${
                            selected
                              ? "border-[#0E7490] bg-cyan-50/75 dark:border-cyan-400 dark:bg-[#0D2334]"
                              : "border-slate-200 bg-slate-50/60 hover:border-cyan-500/40 dark:border-slate-800 dark:bg-[#0B1222]"
                          }`}
                        >
                          <div className="flex items-center justify-between gap-2">
                            <span className="text-xs font-bold text-slate-900 dark:text-white">
                              {p.title}
                            </span>
                            <span className="rounded-md bg-[#0E7490]/15 px-1.5 py-0.5 font-mono text-[10px] font-bold text-[#0E7490] dark:bg-cyan-400/15 dark:text-cyan-300">
                              {p.badge}
                            </span>
                          </div>
                          <p className="mt-1.5 text-[11px] leading-relaxed text-slate-600 dark:text-slate-400">
                            {p.desc}
                          </p>
                        </button>
                      );
                    })}
                  </div>

                  {/* Custom Checkboxes */}
                  {provisionPreset === "custom" && (
                    <div className="mt-3 rounded-xl border border-slate-200 bg-slate-50 p-3.5 dark:border-slate-800 dark:bg-[#0B1222]">
                      <div className="mb-2 flex items-center gap-1.5 text-[11px] font-bold tracking-wider text-slate-500 uppercase dark:text-slate-400">
                        <Sliders className="h-3.5 w-3.5" />
                        Custom Payload Selection
                      </div>
                      <div className="grid grid-cols-2 gap-x-4 gap-y-1.5 text-xs sm:grid-cols-3">
                        {(
                          [
                            ["addPspackforgeMirror", "PSPackForge Payloads Mirror"],
                            [
                              "installOfflineInstaller",
                              mode === "elnino"
                                ? "ElNino Offline (PSPF00014)"
                                : "WebKit Autoloader ELF",
                            ],
                            ["installNexhen", "nexHEN (All-in-One HEN)"],
                            ["installElfldr", "elfldr (:9021)"],
                            [
                              "installKstuffNg",
                              mode === "elnino" ? "kstuff-ng-14xx" : "kstuff-ng",
                            ],
                            ["installKlogsrv", "klogsrv (:3232)"],
                            ["installSyncClock", "PS5 Sync Clock (Auto)"],
                            ["installZftpd", "zftpd (:2120)"],
                            ["installNanodns", "nanoDNS"],
                            ["nanodnsIpv6Guard", "nanoDNS IPv6 Guard (bind6=::)"],
                            ["installHelper", "PSPackForge Helper (:7773)"],
                            ["installDddBypass", "ps5-ddd-bypass"],
                            ["installNpFakeSignin", "NP Fake Signin"],
                            ["installShadowmountplus", "ShadowMountPlus"],
                            ["installDiscordNg", "ps5-discord-ng (Last)"],
                            ["enableAutoloadAtBoot", "Enable Load at Boot"],
                          ] as const
                        ).map(([key, label]) => {
                          const supersededByNexhen =
                            customOpts.installNexhen &&
                            (key === "installElfldr" ||
                              key === "installKstuffNg" ||
                              key === "installKlogsrv" ||
                              key === "installSyncClock");
                          const disabled =
                            supersededByNexhen ||
                            (key === "nanodnsIpv6Guard" && !customOpts.installNanodns);
                          return (
                            <label
                              key={key}
                              className={`inline-flex items-center gap-2 ${
                                disabled
                                  ? "cursor-not-allowed opacity-45"
                                  : "cursor-pointer text-slate-700 dark:text-slate-300"
                              }`}
                            >
                              <input
                                type="checkbox"
                                disabled={disabled}
                                checked={Boolean(customOpts[key])}
                                onChange={(e) => {
                                  const checked = e.target.checked;
                                  setCustomOpts((prev) => {
                                    if (key === "installNexhen" && checked) {
                                      return {
                                        ...prev,
                                        installNexhen: true,
                                        installElfldr: false,
                                        installKstuffNg: false,
                                        installKlogsrv: false,
                                        installSyncClock: false,
                                      };
                                    }
                                    return { ...prev, [key]: checked };
                                  });
                                }}
                                className="h-3.5 w-3.5 rounded accent-[#0E7490] dark:accent-[#06B6D4]"
                              />
                              <span>{label}</span>
                            </label>
                          );
                        })}
                      </div>
                    </div>
                  )}

                  {/* Optional Collapsible Custom Local Payload Sender */}
                  <div className="mt-4">
                    <button
                      type="button"
                      onClick={() => setShowCustomSender((v) => !v)}
                      className="inline-flex items-center gap-1.5 text-[11px] font-semibold text-slate-500 hover:text-slate-800 dark:text-slate-400 dark:hover:text-slate-200"
                    >
                      {showCustomSender ? (
                        <ChevronDown className="h-3.5 w-3.5" />
                      ) : (
                        <ChevronRight className="h-3.5 w-3.5" />
                      )}
                      Send a custom local .elf / .bin via Payload Manager (:8084)
                    </button>
                    {showCustomSender && (
                      <div className="mt-2 flex gap-2 rounded-xl border border-dashed border-slate-300 bg-slate-50 p-3 dark:border-slate-700 dark:bg-[#0B1222]">
                        <input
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
                                "payload_manager",
                                activeTargetIp,
                                8084,
                                customPath.trim()
                              )
                            )
                          }
                          className="rounded-lg bg-[#0E7490] px-3 py-1.5 text-xs font-bold text-white transition hover:bg-[#155E75] disabled:opacity-45 dark:bg-[#06B6D4] dark:text-slate-950"
                        >
                          Upload &amp; Run
                        </button>
                      </div>
                    )}
                  </div>

                  {/* Step 2 Footer */}
                  <div className="mt-5 flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 pt-4 dark:border-slate-800">
                    <button
                      type="button"
                      disabled={!!busy}
                      onClick={() => setWizardStep(1)}
                      className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-slate-50 px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-100 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
                    >
                      <ArrowLeft className="h-3.5 w-3.5" />
                      Back
                    </button>

                    <button
                      type="button"
                      disabled={!!busy || !activeTargetIp}
                      onClick={handleProvisionPs5}
                      className="inline-flex items-center gap-2 rounded-xl bg-[#0E7490] px-5 py-2 text-xs font-bold text-white shadow-sm transition hover:bg-[#155E75] disabled:opacity-45 dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
                    >
                      {busy === "provision" ? (
                        <Loader2 className="h-4 w-4 animate-spin" />
                      ) : (
                        <Rocket className="h-3.5 w-3.5" />
                      )}
                      {busy === "provision" ? "Provisioning PS5..." : "Provision PS5"}
                    </button>
                  </div>
                </section>
              )}

              {/* STEP 3: Done */}
              {wizardStep === 3 && (
                <section className="rounded-2xl border border-slate-200 bg-white p-6 text-center shadow-sm dark:border-slate-800 dark:bg-[#0F172A]">
                  <div className="mx-auto flex h-14 w-14 items-center justify-center rounded-full bg-emerald-500/15 text-emerald-600 dark:text-emerald-400">
                    <CheckCircle2 className="h-8 w-8" />
                  </div>
                  <h2 className="mt-3 font-wordmark text-lg font-bold text-slate-900 dark:text-white">
                    Enjoy Your Jailbroken PS5
                  </h2>
                  <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
                    Provisioned on{" "}
                    <code className="font-mono font-semibold text-slate-900 dark:text-slate-100">
                      {provisionResult?.host || activeTargetIp}
                    </code>{" "}
                    via Payload Manager (<code className="font-mono">:8084</code>).
                  </p>

                  {provisionResult && provisionResult.completedSteps.length > 0 && (
                    <div className="mx-auto mt-4 max-w-2xl rounded-xl border border-emerald-500/30 bg-emerald-500/10 p-4 text-left text-xs text-emerald-900 dark:text-emerald-200">
                      <ul className="space-y-1.5">
                        {provisionResult.completedSteps.map((step, i) => (
                          <li key={i} className="flex items-start gap-2">
                            <Check className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-600 dark:text-emerald-400" />
                            <span>{step}</span>
                          </li>
                        ))}
                      </ul>
                    </div>
                  )}

                  {provisionResult && provisionResult.warnings.length > 0 && (
                    <div className="mx-auto mt-3 max-w-2xl rounded-xl border border-amber-500/35 bg-amber-500/10 p-4 text-left text-xs text-amber-900 dark:text-amber-200">
                      <ul className="list-disc space-y-1 pl-4">
                        {provisionResult.warnings.map((w, i) => (
                          <li key={i}>{w}</li>
                        ))}
                      </ul>
                    </div>
                  )}

                  <div className="mx-auto mt-4 max-w-2xl rounded-xl border border-slate-200 bg-slate-50 px-4 py-3 text-left text-xs text-slate-700 dark:border-slate-800 dark:bg-[#0B1222] dark:text-slate-300">
                    <strong className="text-slate-900 dark:text-white">
                      Final steps on your PS5:
                    </strong>{" "}
                    Set PS5 Primary DNS to{" "}
                    <code className="rounded bg-slate-200 px-1.5 py-0.5 font-mono font-semibold text-slate-900 dark:bg-slate-800 dark:text-cyan-300">
                      127.0.0.1
                    </code>{" "}
                    (Secondary <code className="font-mono">0.0.0.0</code>), then restart your PS5
                    and launch{" "}
                    <strong>
                      {mode === "elnino" ? "ElNino Offline" : "WebKit Autoloader"}
                    </strong>{" "}
                    once so Payload Manager runs your new <strong>Load at Boot</strong> sequence
                    cleanly.
                  </div>

                  <div className="mt-5 flex flex-wrap items-center justify-center gap-2.5">
                    {(provisionResult?.helperOnline || preRebootHelperOnline) && (
                      <button
                        type="button"
                        disabled={!!busy || !activeTargetIp}
                        onClick={handleRebootPs5}
                        className="inline-flex items-center gap-1.5 rounded-xl bg-amber-600 px-4 py-2 text-xs font-bold text-white hover:bg-amber-700 disabled:opacity-45"
                      >
                        {busy === "reboot" ? (
                          <Loader2 className="h-3.5 w-3.5 animate-spin" />
                        ) : (
                          <RotateCw className="h-3.5 w-3.5" />
                        )}
                        Restart PS5 Now
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() => setWizardStep(2)}
                      className="rounded-xl border border-slate-300 bg-slate-50 px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
                    >
                      Provision Again
                    </button>
                    <button
                      type="button"
                      onClick={() => setWizardStep(1)}
                      className="rounded-xl bg-[#0E7490] px-4 py-2 text-xs font-bold text-white hover:bg-[#155E75] dark:bg-[#06B6D4] dark:text-slate-950"
                    >
                      Done
                    </button>
                  </div>
                </section>
              )}
            </div>
          ) : (
            /* PS4 WebKitty 2-Column Dashboard */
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
                  Protected Internet Access DNS routes User&apos;s Guide requests to this PC, blocks
                  Sony updates &amp; telemetry (<code className="font-mono">NXDOMAIN</code>), and
                  forwards non-Sony LAN lookups so Payload Manager mirrors work online.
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

                  <div className="flex flex-wrap gap-2 pt-1">
                    <button
                      type="button"
                      disabled={!!busy}
                      onClick={handleStartStop}
                      className={`inline-flex flex-1 items-center justify-center gap-2 rounded-xl px-4 py-2.5 text-xs font-bold shadow-sm transition disabled:opacity-50 ${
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
                      className="inline-flex flex-1 items-center justify-center gap-2 rounded-xl bg-[#4338CA] px-4 py-2.5 text-xs font-bold text-white shadow-sm transition hover:bg-[#3730A3] disabled:opacity-50 dark:bg-[#4F46E5] dark:hover:bg-[#6366F1]"
                    >
                      {busy === "sync" ? (
                        <Loader2 className="h-4 w-4 animate-spin" />
                      ) : (
                        <Download className="h-3.5 w-3.5" />
                      )}
                      Sync WebKitty
                    </button>

                    {activeModeCard.files > 0 && (
                      <button
                        type="button"
                        disabled={running || !!busy}
                        onClick={handleClearAssets}
                        title={
                          running
                            ? "Stop the Jailbreak Host before clearing synced files"
                            : `Remove locally synced ${activeModeCard.title} files to free disk space`
                        }
                        className="inline-flex items-center justify-center gap-1.5 rounded-xl border border-slate-300 bg-slate-50 px-3 py-2.5 text-xs font-semibold text-slate-700 transition hover:border-rose-400 hover:text-rose-700 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200 dark:hover:border-rose-500/60 dark:hover:text-rose-300"
                      >
                        {busy === "clear_assets" ? (
                          <Loader2 className="h-3.5 w-3.5 animate-spin" />
                        ) : (
                          <Trash2 className="h-3.5 w-3.5" />
                        )}
                        Clear
                        {activeModeCard.sizeBytes > 0 && (
                          <span className="font-mono text-[10px] opacity-80">
                            ({formatBytes(activeModeCard.sizeBytes)})
                          </span>
                        )}
                      </button>
                    )}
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
                      onBlur={() => void persistConsoleIp(consoleIp)}
                      placeholder={status?.detectedClientIp ? `Auto: ${status.detectedClientIp}` : "e.g. 192.168.1.50"}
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
                              api.sendPs4Helper(activeTargetIp, ps4BinLoaderPort)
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
                                activeTargetIp,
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
                                activeTargetIp,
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
                              api.sendWebkittyBin("ps4_websrv", activeTargetIp, ps4BinLoaderPort)
                            )
                          }
                          className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
                        >
                          PS4-Websrv
                        </button>
                      </>
                    ) : null}

                    <button
                      type="button"
                      disabled={!canPush}
                      onClick={() =>
                        void runAction("nanodns", () =>
                          api.sendNanoDns(sendMode, activeTargetIp, parsedPayloadPort)
                        )
                      }
                      className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-semibold text-slate-800 transition hover:border-cyan-500 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
                    >
                      <Server className="h-3.5 w-3.5 text-[#0E7490] dark:text-cyan-400" />
                      Push nanoDNS
                    </button>
                  </div>

                  <p className="rounded-lg border border-cyan-500/25 bg-cyan-500/5 px-2.5 py-1.5 text-[11px] leading-relaxed text-slate-600 dark:text-slate-300">
                    <strong className="text-[#0E7490] dark:text-cyan-300">
                      PS4 Helper (:7773)
                    </strong>{" "}
                    includes a built-in <strong className="text-slate-800 dark:text-white">RPI (:12800)</strong>{" "}
                    server for instant remote PKG installation and automatically yields/falls back
                    to any existing RPI app or payload already running on <code className="font-mono">:12800</code>.
                  </p>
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
                          activeTargetIp,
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
          )}

          {/* 3. Collapsible Full-Width Obsidian Terminal Log */}
          <section
            className={`${
              isPs5Wizard ? "mx-auto w-full max-w-4xl" : "w-full"
            } rounded-2xl border border-slate-200 bg-white p-4 shadow-sm dark:border-slate-800 dark:bg-[#0F172A]`}
          >
            <div className="flex items-center justify-between gap-2">
              <button
                type="button"
                onClick={() => setLogExpanded((v) => !v)}
                aria-expanded={logExpanded}
                className="flex items-center gap-2 text-left"
              >
                {logExpanded ? (
                  <ChevronDown className="h-4 w-4 text-slate-500 dark:text-slate-400" />
                ) : (
                  <ChevronRight className="h-4 w-4 text-slate-500 dark:text-slate-400" />
                )}
                <Terminal className="h-4 w-4 text-[#0E7490] dark:text-cyan-400" />
                <h2 className="font-wordmark text-sm font-bold text-slate-900 dark:text-white">
                  Live Server &amp; DNS Activity
                </h2>
                <span className="rounded-full bg-slate-100 px-2 py-0.5 font-mono text-[11px] text-slate-600 dark:bg-slate-800 dark:text-slate-400">
                  {status?.logs.length ?? 0} events
                </span>
              </button>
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
                  onClick={() => {
                    void api.openLogWindow().catch((err) => {
                      setToast({ ok: false, msg: `Could not open log window: ${String(err)}` });
                    });
                  }}
                  title="Open Server Activity Log in a dedicated resizable window"
                  className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300"
                >
                  <ExternalLink className="h-3 w-3" />
                  Pop Out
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

            {logExpanded && (
              <div className="mt-2.5 h-44 overflow-y-auto rounded-xl border border-slate-800 bg-[#050810] p-3 font-mono text-xs leading-relaxed">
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
                        : line.includes("PS4 Helper") ||
                          line.includes("PS5 Helper") ||
                          line.includes("[Provision]")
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
            )}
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
