import type { PlanEntry } from "../protocol/session.ts";

const longestLabel = 40;
const keptLabelCount = 4;
const longestEntry = 240;
const keptEntryCount = 50;
const longestText = 64 * 1024;
const roomForWhatTheHostCollapses = 4;
const somethingToDraw = /\S/u;

export function contextWithinLimits(context: string[]): string[] {
  return context
    .filter((label) => somethingToDraw.test(label))
    .slice(0, keptLabelCount)
    .map((label) => shortened(label, longestLabel));
}

export function entriesWithinLimits(entries: PlanEntry[]): PlanEntry[] {
  return entries
    .filter((entry) => somethingToDraw.test(entry.content))
    .slice(-keptEntryCount)
    .map((entry) => ({ ...entry, content: shortened(entry.content, longestEntry) }));
}

export function textWithinLimit(text: string): string {
  if (text.length <= longestText + 1) {
    return text;
  }
  const end = text.slice(-(longestText + 1));
  return isLowSurrogate(end.charCodeAt(0)) ? text.slice(-(longestText + 2)) : end;
}

function shortened(text: string, limit: number): string {
  const kept: string[] = [];
  for (const character of text.trimStart()) {
    if (kept.length === limit * roomForWhatTheHostCollapses) {
      break;
    }
    kept.push(character);
  }
  return kept.join("");
}

function isLowSurrogate(codeUnit: number): boolean {
  return codeUnit >= 0xdc_00 && codeUnit <= 0xdf_ff;
}
