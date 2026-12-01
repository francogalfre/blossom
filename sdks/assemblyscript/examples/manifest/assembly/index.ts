import {
  FilesPermission,
  Indicator,
  Plugin,
  PluginManifest,
  Refusal,
  files,
  register,
  text,
} from "@blossom/assemblyscript";

import { KINDS } from "./kind";
import { Project } from "./project";

export { command, describe, indicator, panel } from "@blossom/assemblyscript";

const NAME = "Manifest";
const UNNAMED = "Unnamed";
const UNREADABLE = "Unreadable";
const LONGEST_VERSION = 15;

class Found {
  project: Project | null;
  reason: string;

  constructor(project: Project | null, reason: string) {
    this.project = project;
    this.reason = reason;
  }
}

class Manifest extends Plugin {
  describe(): PluginManifest {
    const granted = new FilesPermission();
    granted.paths = KINDS.map<string>((kind) => kind.path);
    const manifest = new PluginManifest();
    manifest.displayName = NAME;
    manifest.contributions.indicator = true;
    manifest.permissions.files = granted;
    return manifest;
  }

  indicator(): Indicator | null {
    const found = foundProject();
    const indicator = new Indicator();
    const project = found.project;
    if (project === null) {
      indicator.label = NAME;
      indicator.value = found.reason;
    } else {
      indicator.label = project.label;
      indicator.value = shown(project);
    }
    return indicator;
  }
}

function foundProject(): Found {
  for (let index = 0; index < KINDS.length; index++) {
    const kind = KINDS[index];
    const reply = files.readText(kind.path);
    const content = reply.answer;
    if (content !== null) {
      return new Found(kind.read(content), UNREADABLE);
    }
    const refusal = reply.refusal;
    if (refusal == Refusal.notAllowed) {
      continue;
    }
    if (refusal == Refusal.notGranted) {
      return new Found(null, "Not granted");
    }
    if (refusal == Refusal.tooLarge) {
      return new Found(null, "Too large");
    }
    return new Found(null, UNREADABLE);
  }
  return new Found(null, "No manifest");
}

function shown(project: Project): string {
  const longest = Indicator.maximumValueLength;
  let version: string | null = null;
  const declared = project.version;
  if (declared !== null) {
    const line = text.line(declared, longest);
    if (line !== null && line.length <= LONGEST_VERSION && !line.includes(" ")) {
      version = line;
    }
  }
  const room = version === null ? longest : longest - version.length - 1;
  let name: string | null = null;
  const named = project.name;
  if (named !== null) {
    name = text.line(named, room);
  }
  const shownName = name === null ? UNNAMED : name;
  return version === null ? shownName : shownName + " " + version;
}

register(new Manifest());
