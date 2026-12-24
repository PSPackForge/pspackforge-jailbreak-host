// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

import { useMemo, useState } from "react";
import { CheckCircle2, PlusCircle, Sparkles, Tag, Wrench, X, Zap } from "lucide-react";
import { getParsedChangelog } from "./changelog";

function renderInlineMarkdown(text: string) {
  const tokens = text.split(/(\*\*[^*]+\*\*|`[^`]+`)/g);
  return tokens.map((tok, i) => {
    if (tok.startsWith("**") && tok.endsWith("**")) {
      return (
        <strong key={i} className="font-semibold text-slate-900 dark:text-white">
          {tok.slice(2, -2)}
        </strong>
      );
    }
    if (tok.startsWith("`") && tok.endsWith("`")) {
      return (
        <code
          key={i}
          className="rounded bg-slate-200/80 px-1 py-0.5 font-mono text-[11px] text-[#0E7490] dark:bg-slate-800 dark:text-cyan-300"
        >
          {tok.slice(1, -1)}
        </code>
      );
    }
    return <span key={i}>{tok}</span>;
  });
}

function categoryStyle(category: string) {
  const lower = category.toLowerCase();
  if (lower.includes("add")) {
    return {
      icon: PlusCircle,
      badge: "border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300",
    };
  }
  if (lower.includes("improv")) {
    return {
      icon: Zap,
      badge: "border-indigo-500/30 bg-indigo-500/10 text-indigo-700 dark:border-cyan-500/30 dark:bg-cyan-500/10 dark:text-cyan-300",
    };
  }
  if (lower.includes("fix")) {
    return {
      icon: Wrench,
      badge: "border-amber-500/30 bg-amber-500/10 text-amber-700 dark:text-amber-300",
    };
  }
  return {
    icon: CheckCircle2,
    badge: "border-slate-300 bg-slate-100 text-slate-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300",
  };
}

export function ChangelogModal({
  open,
  version,
  autoTriggered,
  onClose,
}: {
  open: boolean;
  version: string;
  autoTriggered: boolean;
  onClose: () => void;
}) {
  const releases = useMemo(() => getParsedChangelog(), []);
  const [selected, setSelected] = useState<string>("all");

  if (!open) return null;

  const visible =
    selected === "all" ? releases : releases.filter((r) => r.version === selected);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/60 p-4 backdrop-blur-md dark:bg-black/75"
      onClick={onClose}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="jb-changelog-title"
        className="relative flex max-h-[86vh] w-full max-w-[680px] flex-col overflow-hidden rounded-3xl border border-slate-200/90 bg-white shadow-2xl dark:border-slate-700/80 dark:bg-[#0B1221]"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="h-1 w-full bg-gradient-to-r from-[#4F46E5] via-[#06B6D4] to-[#4F46E5]" />

        <button
          type="button"
          onClick={onClose}
          aria-label="Close What's New dialog"
          className="absolute right-4 top-4 z-10 rounded-full border border-slate-200 bg-white/90 p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-900 dark:border-slate-700 dark:bg-slate-900/80 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-white"
        >
          <X className="h-4 w-4" />
        </button>

        <div className="shrink-0 border-b border-slate-200/80 bg-gradient-to-b from-slate-50 via-white to-white px-6 pb-4 pt-6 text-center dark:border-slate-800 dark:from-[#111C33] dark:via-[#0D1628] dark:to-[#0B1221]">
          <div className="mx-auto flex h-12 w-12 items-center justify-center rounded-2xl border border-indigo-500/25 bg-gradient-to-br from-indigo-500/15 to-cyan-500/15 text-indigo-600 dark:border-cyan-400/30 dark:text-cyan-400">
            <Sparkles className="h-5 w-5" />
          </div>
          <div className="mt-3 flex items-center justify-center gap-2">
            <h2
              id="jb-changelog-title"
              className="font-wordmark text-xl font-bold text-slate-900 dark:text-white"
            >
              What&apos;s New in Jailbreak Host
            </h2>
            <span className="rounded-full border border-indigo-500/30 bg-indigo-500/10 px-2.5 py-0.5 font-mono text-[11px] font-semibold text-indigo-700 dark:border-cyan-400/30 dark:bg-cyan-400/10 dark:text-cyan-300">
              v{version}
            </span>
          </div>
          <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
            {autoTriggered
              ? "Welcome to this release! Here is what changed in PSPackForge Jailbreak Host."
              : "Release history and feature highlights for PSPackForge Jailbreak Host."}
          </p>

          {releases.length > 1 && (
            <div className="mt-3 flex justify-center">
              <select
                aria-label="Filter release version"
                value={selected}
                onChange={(e) => setSelected(e.target.value)}
                className="rounded-lg border border-slate-300 bg-white px-3 py-1 text-xs font-medium text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
              >
                <option value="all">All Releases ({releases.length})</option>
                {releases.map((r) => (
                  <option key={r.version} value={r.version}>
                    v{r.version} {r.date ? `(${r.date})` : ""}
                  </option>
                ))}
              </select>
            </div>
          )}
        </div>

        <div className="flex-1 space-y-5 overflow-y-auto px-6 py-5">
          {visible.map((rel) => (
            <div key={rel.version} className="space-y-3">
              <div className="flex items-center gap-2">
                <Tag className="h-3.5 w-3.5 text-[#0E7490] dark:text-cyan-400" />
                <span className="font-wordmark text-sm font-bold text-slate-900 dark:text-white">
                  v{rel.version}
                </span>
                {rel.date && (
                  <span className="font-mono text-[11px] text-slate-500 dark:text-slate-400">
                    {rel.date}
                  </span>
                )}
              </div>

              {rel.sections.map((sec) => {
                const style = categoryStyle(sec.category);
                const Icon = style.icon;
                return (
                  <div key={sec.category} className="space-y-2">
                    <span
                      className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-bold ${style.badge}`}
                    >
                      <Icon className="h-3 w-3" />
                      {sec.category}
                    </span>
                    <ul className="space-y-2 pl-1 text-xs leading-relaxed text-slate-700 dark:text-slate-300">
                      {sec.items.map((item, idx) => (
                        <li key={idx} className="flex items-start gap-2">
                          <span className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-[#0E7490] dark:bg-cyan-400" />
                          <span>{renderInlineMarkdown(item)}</span>
                        </li>
                      ))}
                    </ul>
                  </div>
                );
              })}
            </div>
          ))}
        </div>

        <div className="flex shrink-0 items-center justify-between border-t border-slate-200 px-6 py-3.5 dark:border-slate-800">
          <span className="text-[11px] text-slate-500 dark:text-slate-400">
            PSPackForge · Enyutech LLC
          </span>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg bg-[#0E7490] px-4 py-1.5 text-xs font-bold text-white hover:bg-[#155E75] dark:bg-[#06B6D4] dark:text-slate-950 dark:hover:bg-[#22D3EE]"
          >
            Got it
          </button>
        </div>
      </div>
    </div>
  );
}
