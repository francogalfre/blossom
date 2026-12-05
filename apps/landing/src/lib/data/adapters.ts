import type { LogoName, TileColors } from "@/components/ui/logo";

export type Adapter = {
  identifier: string;
  name: string;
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

function pictured(identifier: string, name: string, picture: string = identifier): Adapter {
  return { ...agent(identifier, name), picture };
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
    name: "OpenCode",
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
  pictured("antigravity", "Antigravity CLI"),
  pictured("grok", "Grok Build"),
  pictured("kiro", "Kiro CLI"),
  pictured("qoder", "Qoder CLI"),
  pictured("zcode", "ZCode"),
  pictured("devin", "Devin CLI"),
  pictured("codebuddy", "CodeBuddy Code"),
  pictured("droid", "Droid"),
  pictured("codewhale", "Codewhale"),
  pictured("trae", "Trae"),
  pictured("qoderwork", "QoderWork", "qoder"),
  pictured("qwenwork", "QwenWork", "qwen"),
  pictured("omp", "Oh My Pi"),
  pictured("gjc", "Gajae-Code"),
  pictured("amp", "Amp"),
  pictured("mimo", "MiMoCode"),
];

export const featured = adapters.slice(0, 8);

export const agents = adapters.filter((adapter) => adapter.kind === "Agent");

export function adapterNamed(identifier: string): Adapter {
  const adapter = adapters.find((candidate) => candidate.identifier === identifier);
  if (adapter === undefined) {
    throw new Error(`The landing lists no adapter named ${identifier}`);
  }
  return adapter;
}
