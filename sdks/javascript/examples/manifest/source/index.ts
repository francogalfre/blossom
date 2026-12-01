import {
  CONTRACT_VERSION,
  type Indicator,
  IndicatorLimits,
  type PluginManifest,
  Refusal,
  files,
  plugin,
  text,
} from "@blossom/javascript";

import { KINDS, type Project } from "./kind";

const NAME = "Manifest";
const UNNAMED = "Unnamed";
const UNREADABLE = "Unreadable";
const LONGEST_VERSION = 15;
const LONGEST_INDICATOR = IndicatorLimits.maximumValueLength;
const REFUSED = new Map<Refusal, string>([
  [Refusal.notGranted, "Not granted"],
  [Refusal.tooLarge, "Too large"],
]);

function manifest(): PluginManifest {
  return {
    contractVersion: CONTRACT_VERSION,
    displayName: NAME,
    contributions: { indicator: true },
    permissions: { files: { paths: KINDS.map((kind) => kind.path) } },
  };
}

function indicated(): Indicator {
  const found = foundProject();
  return typeof found === "string"
    ? { label: NAME, value: found }
    : { label: found.label, value: shown(found) };
}

function foundProject(): Project | string {
  for (const kind of KINDS) {
    const reply = files.readText(kind.path);
    if ("answered" in reply) {
      return kind.read(reply.answered) ?? UNREADABLE;
    }
    if (reply.refused !== Refusal.notAllowed) {
      return REFUSED.get(reply.refused) ?? UNREADABLE;
    }
  }
  return "No manifest";
}

function shown(project: Project): string {
  const line = project.version === null ? null : text.line(project.version, LONGEST_INDICATOR);
  const version =
    line !== null && line.length <= LONGEST_VERSION && !line.includes(" ") ? line : null;
  const room = version === null ? LONGEST_INDICATOR : LONGEST_INDICATOR - version.length - 1;
  const name = (project.name === null ? null : text.line(project.name, room)) ?? UNNAMED;
  return version === null ? name : `${name} ${version}`;
}

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: indicated,
});
