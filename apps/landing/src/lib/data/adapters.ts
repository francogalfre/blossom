import type { LogoName, TileColors } from "@/components/ui/logo";

export type Adapter = {
  identifier: string;
  name: string;
  kind: "Agent" | "Pipelines";
  logo: LogoName;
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
  {
    identifier: "actions",
    name: "GitHub Actions",
    kind: "Pipelines",
    logo: "github",
    colors: { background: "#ffffff", foreground: "#181717" },
  },
];

export function findAdapter(identifier: string): Adapter | undefined {
  return adapters.find((adapter) => adapter.identifier === identifier);
}
