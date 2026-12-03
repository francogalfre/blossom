import type { LogoName, TileColors } from "@/components/ui/logo";

export type Listing = {
  identifier: string;
  name: string;
};

export type Adapter = Listing & {
  kind: "Agent" | "Pipelines";
  logo: LogoName | undefined;
  colors: TileColors;
  picture?: string;
};

const neutral: TileColors = { background: "#ffffff", foreground: "#000000" };

const claude: Adapter = {
  identifier: "claude",
  name: "Claude Code",
  kind: "Agent",
  logo: "claude",
  colors: { background: "#d97757", foreground: "#ffffff" },
};

function agent(identifier: string, name: string, logo?: LogoName): Adapter {
  return { identifier, name, kind: "Agent", logo, colors: neutral };
}

function pictured(identifier: string, name: string): Adapter {
  return { ...agent(identifier, name), picture: identifier };
}

export const adapters: readonly Adapter[] = [
  claude,
  {
    identifier: "codex",
    name: "Codex",
    kind: "Agent",
    logo: "codex",
    colors: neutral,
  },
  {
    identifier: "gemini",
    name: "Gemini CLI",
    kind: "Agent",
    logo: "gemini",
    colors: { background: "#ffffff", foreground: "#0f7ffd", gradient: "#a292fd" },
  },
  {
    identifier: "cursor",
    name: "Cursor CLI",
    kind: "Agent",
    logo: "cursor",
    colors: neutral,
  },
  {
    identifier: "copilot",
    name: "GitHub Copilot CLI",
    kind: "Agent",
    logo: "copilot",
    colors: neutral,
  },
  {
    identifier: "opencode",
    name: "OpenCode 2",
    kind: "Agent",
    logo: "opencode",
    colors: neutral,
  },
  agent("pi", "Pi", "pi"),
  {
    identifier: "actions",
    name: "GitHub Actions",
    kind: "Pipelines",
    logo: undefined,
    colors: neutral,
    picture: "actions",
  },
  pictured("hermes", "Hermes Agent"),
  pictured("vibe", "Mistral Vibe"),
  pictured("qwen", "Qwen Code"),
  pictured("kimi", "Kimi Code"),
];

const unshownAdapters: readonly Listing[] = [
  { identifier: "antigravity", name: "Antigravity CLI" },
  { identifier: "grok", name: "Grok Build" },
  { identifier: "kiro", name: "Kiro CLI" },
  { identifier: "qoder", name: "Qoder CLI" },
  { identifier: "zcode", name: "ZCode" },
  { identifier: "devin", name: "Devin CLI" },
  { identifier: "codebuddy", name: "CodeBuddy Code" },
  { identifier: "droid", name: "Droid" },
  { identifier: "codewhale", name: "Codewhale" },
  { identifier: "trae", name: "Trae" },
  { identifier: "qoderwork", name: "QoderWork" },
  { identifier: "qwenwork", name: "QwenWork" },
  { identifier: "omp", name: "Oh My Pi" },
  { identifier: "gjc", name: "Gajae-Code" },
  { identifier: "amp", name: "Amp" },
  { identifier: "mimo", name: "MiMoCode" },
];

export const featured = adapters.slice(0, 7);

export const listings: readonly Listing[] = [...adapters, ...unshownAdapters];

export function findAdapter(identifier: string): Adapter | undefined {
  return adapters.find((adapter) => adapter.identifier === identifier);
}
