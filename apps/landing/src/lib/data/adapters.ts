import type { LogoName, TileColors } from "@/components/ui/logo";

export type Adapter = {
  identifier: string;
  name: string;
  kind: "Agent" | "Pipelines";
  logo: LogoName | undefined;
  colors: TileColors;
};

const neutral: TileColors = { background: "#ffffff", foreground: "#000000" };

const claude: Adapter = {
  identifier: "claude",
  name: "Claude Code",
  kind: "Agent",
  logo: "claude",
  colors: { background: "#d97757", foreground: "#ffffff" },
};

function agent(
  identifier: string,
  name: string,
  logo?: LogoName,
  colors: TileColors = neutral,
): Adapter {
  return { identifier, name, kind: "Agent", logo, colors };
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
  agent("antigravity", "Antigravity CLI"),
  agent("grok", "Grok Build"),
  agent("kiro", "Kiro CLI"),
  agent("kimi", "Kimi Code", "kimi"),
  agent("vibe", "Mistral Vibe", "mistral", { background: "#fa520f", foreground: "#000000" }),
  agent("qoder", "Qoder CLI"),
  agent("qwen", "Qwen Code", "qwen", { background: "#6950ef", foreground: "#ffffff" }),
  agent("zcode", "ZCode"),
  agent("devin", "Devin CLI"),
  agent("codebuddy", "CodeBuddy Code", "codebuddy", {
    background: "#6c4dff",
    foreground: "#ffffff",
  }),
  agent("droid", "Droid"),
  agent("codewhale", "Codewhale"),
  agent("hermes", "Hermes Agent"),
  agent("trae", "Trae", "trae", { background: "#32f08c", foreground: "#000000" }),
  agent("qoderwork", "QoderWork"),
  agent("qwenwork", "QwenWork", "qwen", { background: "#6950ef", foreground: "#ffffff" }),
  agent("pi", "Pi", "pi"),
  agent("omp", "Oh My Pi"),
  agent("gjc", "Gajae-Code"),
  agent("amp", "Amp"),
  agent("mimo", "MiMoCode"),
  {
    identifier: "actions",
    name: "GitHub Actions",
    kind: "Pipelines",
    logo: "actions",
    colors: { background: "#2088ff", foreground: "#ffffff" },
  },
];

export function findAdapter(identifier: string): Adapter | undefined {
  return adapters.find((adapter) => adapter.identifier === identifier);
}
