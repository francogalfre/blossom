import type { LogoName, TileColors } from "@/components/ui/logo";

export type Adapter = {
  identifier: string;
  name: string;
  kind: "Agent" | "Pipelines";
  shows: string;
  answers: string;
  state: string;
  guide: string;
  logo: LogoName;
  colors: TileColors;
};

const neutral: TileColors = { background: "#f2f2f0", foreground: "#000000" };

export const claude: Adapter = {
  identifier: "claude",
  name: "Claude Code",
  kind: "Agent",
  shows: "Sessions, status, steps and subagents.",
  answers: "Permission requests and questions of one choice.",
  state: "Tested with headless runs, not yet in an interactive session.",
  guide: "adapters/claude/README.md",
  logo: "claude",
  colors: { background: "#d97757", foreground: "#ffffff" },
};

export const adapters: readonly Adapter[] = [
  claude,
  {
    identifier: "codex",
    name: "Codex",
    kind: "Agent",
    shows: "Sessions and status.",
    answers: "Approvals.",
    state: "Not run against the real tool yet.",
    guide: "adapters/codex/README.md",
    logo: "codex",
    colors: neutral,
  },
  {
    identifier: "gemini",
    name: "Gemini CLI",
    kind: "Agent",
    shows: "Sessions, status, and when it waits for a confirmation.",
    answers: "Nothing: confirmations are answered in Gemini CLI.",
    state: "Not run against the real tool yet.",
    guide: "adapters/gemini/README.md",
    logo: "gemini",
    colors: { background: "#8e75b2", foreground: "#000000" },
  },
  {
    identifier: "cursor",
    name: "Cursor CLI",
    kind: "Agent",
    shows: "Sessions, status, the tool in use, steps and subagents.",
    answers: "Nothing: approvals and questions stay in Cursor, unseen.",
    state: "Not run against the real tool yet.",
    guide: "adapters/cursor/README.md",
    logo: "cursor",
    colors: neutral,
  },
  {
    identifier: "copilot",
    name: "GitHub Copilot CLI",
    kind: "Agent",
    shows:
      "Sessions, status, the tool in use, steps, subagents, and when it waits for a permission or a question.",
    answers: "Nothing: permissions and questions are answered in Copilot CLI.",
    state: "Written from its documentation; not run against the real tool yet.",
    guide: "adapters/copilot/README.md",
    logo: "copilot",
    colors: neutral,
  },
  {
    identifier: "opencode",
    name: "OpenCode 2",
    kind: "Agent",
    shows: "Sessions, status, the tool in use, steps and subagents.",
    answers: "Permission requests and questions of one choice.",
    state: "Not run against the real tool yet.",
    guide: "adapters/opencode/README.md",
    logo: "opencode",
    colors: neutral,
  },
  {
    identifier: "actions",
    name: "GitHub Actions",
    kind: "Pipelines",
    shows: "Runs of the repositories you name, with their jobs as stages.",
    answers: "Nothing: a run waiting for a review raises a request that opens GitHub.",
    state: "Read from real repositories, not yet followed in the notch.",
    guide: "adapters/actions/README.md",
    logo: "github",
    colors: { background: "#f2f2f0", foreground: "#181717" },
  },
];
