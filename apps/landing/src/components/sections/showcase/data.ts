import { documentation } from "@/lib/links";

type ShowcaseBackdrop = "sand" | "stone" | "clay" | "sage" | "paper";

export type ShowcaseVisual = "requests" | "sessions" | "terminal" | "plugins";

type ShowcaseLink = {
  label: string;
  href: string;
  external: boolean;
};

type ShowcaseContent = {
  identifier: string;
  reversed: boolean;
  backdrop: ShowcaseBackdrop;
  title: string;
  description: string;
  visual: ShowcaseVisual;
};

export type Showcase = ShowcaseContent & ({ link: ShowcaseLink } | { command: string });

export const showcases: readonly Showcase[] = [
  {
    identifier: "requests",
    reversed: false,
    backdrop: "stone",
    title: "Approve requests without leaving your flow",
    description:
      "Review diffs, shell commands, and plans right from the notch without stealing keyboard focus.",
    link: {
      label: "Learn about request panels",
      href: documentation("privacy.md"),
      external: false,
    },
    visual: "requests",
  },
  {
    identifier: "sessions",
    reversed: true,
    backdrop: "clay",
    title: "Agents run autonomously, in parallel",
    description:
      "Track Claude Code, Codex, OpenCode, and 25+ harnesses side by side in one unified inbox.",
    link: {
      label: "Explore supported adapters",
      href: documentation("decisions/connecting.md"),
      external: false,
    },
    visual: "sessions",
  },
  {
    identifier: "terminal",
    reversed: false,
    backdrop: "sage",
    title: "In every terminal, at every step",
    description:
      "Blossom connects through native hooks and modules, jumping straight back to your exact tab or pane.",
    command: "brew install galfrevn/blossom/blossom",
    visual: "terminal",
  },
  {
    identifier: "plugins",
    reversed: true,
    backdrop: "sand",
    title: "Extend the notch with sandboxed plugins",
    description:
      "Monitor CI pipelines, PR reviews, deployments, and timers in Rust, AssemblyScript, or JavaScript.",
    link: {
      label: "Read the plugin guide",
      href: documentation("plugins.md"),
      external: false,
    },
    visual: "plugins",
  },
];
