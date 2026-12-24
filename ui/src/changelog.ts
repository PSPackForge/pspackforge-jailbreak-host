// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

import releaseNotesRaw from "../../docs/release-notes.md?raw";

export interface ChangelogSection {
  category: string;
  items: string[];
}

export interface ChangelogRelease {
  version: string;
  date?: string;
  sections: ChangelogSection[];
}

export function getParsedChangelog(): ChangelogRelease[] {
  const releases: ChangelogRelease[] = [];
  let currentRelease: ChangelogRelease | null = null;
  let currentSection: ChangelogSection | null = null;

  for (const rawLine of releaseNotesRaw.split(/\r?\n/)) {
    const line = rawLine.trim();
    const relMatch = line.match(/^##\s+\[([^\]]+)\](?:\s*[—–-]\s*(.+))?$/);
    if (relMatch) {
      currentRelease = {
        version: relMatch[1].trim(),
        date: relMatch[2]?.trim(),
        sections: [],
      };
      releases.push(currentRelease);
      currentSection = null;
      continue;
    }

    const secMatch = line.match(/^###\s+(.+)$/);
    if (secMatch && currentRelease) {
      currentSection = { category: secMatch[1].trim(), items: [] };
      currentRelease.sections.push(currentSection);
      continue;
    }

    if (line.startsWith("- ") && currentSection) {
      currentSection.items.push(line.slice(2).trim());
    }
  }

  return releases;
}
