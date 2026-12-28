// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

import { useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Check, Copy, Pin, PinOff, Search, Terminal, Trash2 } from "lucide-react";
import * as api from "./api";

export function LogWindow() {
  const [logs, setLogs] = useState<string[]>([]);
  const [filter, setFilter] = useState("");
  const [autoScroll, setAutoScroll] = useState(true);
  const [pinned, setPinned] = useState(false);
  const [copied, setCopied] = useState(false);
  const [running, setRunning] = useState(false);
  const [lanIp, setLanIp] = useState("");
  const endRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => document.documentElement.classList.toggle("dark", mq.matches);
    apply();
    mq.addEventListener("change", apply);
    return () => mq.removeEventListener("change", apply);
  }, []);

  useEffect(() => {
    if (!api.isTauri()) return;
    const poll = () => {
      void api
        .getStatus()
        .then((st) => {
          setLogs(st.logs);
          setRunning(st.running);
          setLanIp(st.lanIp);
        })
        .catch(() => {});
    };
    poll();
    const timer = window.setInterval(poll, 1500);
    return () => window.clearInterval(timer);
  }, []);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return q ? logs.filter((l) => l.toLowerCase().includes(q)) : logs;
  }, [logs, filter]);

  useEffect(() => {
    if (autoScroll && endRef.current) {
      endRef.current.scrollIntoView({ behavior: "smooth" });
    }
  }, [filtered, autoScroll]);

  const togglePin = async () => {
    if (!api.isTauri()) return;
    const next = !pinned;
    try {
      await getCurrentWindow().setAlwaysOnTop(next);
      setPinned(next);
    } catch {
      // Ignore unsupported platforms
    }
  };

  const handleCopy = async () => {
    if (filtered.length === 0 || !navigator.clipboard) return;
    await navigator.clipboard.writeText(filtered.join("\n"));
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1800);
  };

  const handleClear = async () => {
    if (api.isTauri()) {
      await api.clearLogs().catch(() => {});
    }
    setLogs([]);
  };

  return (
    <div className="flex h-screen flex-col bg-[#F8FAFC] text-[#0F172A] dark:bg-[#0B0F17] dark:text-[#F8FAFC]">
      <header className="flex flex-wrap items-center justify-between gap-2 border-b border-[#E2E8F0] bg-white px-4 py-3 dark:border-slate-800 dark:bg-slate-900/90">
        <div className="flex items-center gap-2">
          <Terminal className="h-4 w-4 text-[#0E7490] dark:text-[#06B6D4]" />
          <h1 className="font-heading text-sm font-bold">Server Activity Log</h1>
          <span className="rounded-full bg-slate-100 px-2 py-0.5 font-mono text-[10px] font-medium text-slate-600 dark:bg-slate-800 dark:text-slate-300">
            {filtered.length}
            {filter.trim() ? ` / ${logs.length}` : ""}
          </span>
          <span
            className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-semibold ${
              running
                ? "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300"
                : "bg-slate-100 text-slate-500 dark:bg-slate-800 dark:text-slate-400"
            }`}
          >
            <span className={`h-1.5 w-1.5 rounded-full ${running ? "bg-emerald-500" : "bg-slate-400"}`} />
            {running ? `Running (${lanIp})` : "Stopped"}
          </span>
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          <div className="relative">
            <Search className="pointer-events-none absolute left-2 top-1/2 h-3 w-3 -translate-y-1/2 text-slate-400" />
            <input
              type="text"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Filter logs..."
              className="w-40 rounded-lg border border-[#E2E8F0] bg-slate-50 py-1 pl-6 pr-2 text-xs text-[#0F172A] focus:border-[#0E7490] focus:outline-none dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
            />
          </div>
          <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#E2E8F0] bg-white px-2.5 py-1 text-[11px] font-medium text-slate-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200">
            <input
              type="checkbox"
              checked={autoScroll}
              onChange={(e) => setAutoScroll(e.target.checked)}
              className="rounded border-slate-300 text-[#0E7490]"
            />
            Auto-scroll
          </label>
          <button
            type="button"
            onClick={() => void togglePin()}
            className={`inline-flex items-center gap-1 rounded-lg border px-2.5 py-1 text-[11px] font-medium ${
              pinned
                ? "border-[#0E7490] bg-[#0E7490] text-white dark:border-[#06B6D4] dark:bg-[#06B6D4] dark:text-slate-950"
                : "border-[#E2E8F0] bg-white text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
            }`}
          >
            {pinned ? <PinOff className="h-3 w-3" /> : <Pin className="h-3 w-3" />}
            {pinned ? "Pinned" : "Pin"}
          </button>
          <button
            type="button"
            disabled={filtered.length === 0}
            onClick={() => void handleCopy()}
            className="inline-flex items-center gap-1 rounded-lg border border-[#E2E8F0] bg-white px-2.5 py-1 text-[11px] font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
          >
            {copied ? <Check className="h-3 w-3 text-emerald-500" /> : <Copy className="h-3 w-3" />}
            {copied ? "Copied" : "Copy"}
          </button>
          <button
            type="button"
            disabled={logs.length === 0}
            onClick={() => void handleClear()}
            className="inline-flex items-center gap-1 rounded-lg border border-[#E2E8F0] bg-white px-2.5 py-1 text-[11px] font-medium text-slate-600 hover:bg-slate-100 disabled:opacity-45 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300"
          >
            <Trash2 className="h-3 w-3" />
            Clear
          </button>
        </div>
      </header>

      <main className="flex-1 overflow-y-auto p-3">
        <div className="min-h-full rounded-xl border border-[#E2E8F0] bg-slate-950 p-3.5 font-mono text-[11px] leading-relaxed text-emerald-300 dark:border-slate-800">
          {filtered.length === 0 ? (
            <span className="text-slate-400">
              {logs.length === 0
                ? "No activity yet. Start the Jailbreak Host server to see live DNS, HTTP, and provisioning logs."
                : "No log lines match your filter."}
            </span>
          ) : (
            filtered.map((line, idx) => <div key={idx}>{line}</div>)
          )}
          <div ref={endRef} />
        </div>
      </main>
    </div>
  );
}
