import { documentation } from "@/lib/links";

export type FrontierCard = {
  title: string;
  description: string;
  linkLabel: string;
  href: string;
  backdrop: "paper" | "stone" | "sand";
  visual: "agents" | "acting" | "privacy";
};

export const cards: readonly FrontierCard[] = [
  {
    title: "Bring any coding agent",
    description:
      "Connect Claude Code, Codex, Gemini CLI, Cursor CLI, OpenCode, and 20+ more over open JSON-RPC.",
    linkLabel: "Explore protocol",
    href: documentation("architecture/protocol.md"),
    backdrop: "paper",
    visual: "agents",
  },
  {
    title: "Act safely from the notch",
    description:
      "Start sessions in fresh git worktrees, send replies, or interrupt turns—only for agents you explicitly enable.",
    linkLabel: "Learn about acting",
    href: documentation("decisions/acting.md"),
    backdrop: "stone",
    visual: "acting",
  },
  {
    title: "Private and native on macOS",
    description:
      "Rust core plus SwiftUI and AppKit. Request diffs stay in memory, hooks stay local, and zero telemetry leaves your Mac.",
    linkLabel: "Read privacy model",
    href: documentation("privacy.md"),
    backdrop: "sand",
    visual: "privacy",
  },
];
