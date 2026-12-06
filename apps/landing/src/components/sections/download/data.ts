import { documentation, repository } from "@/lib/links";

export const brewInstallCommand = "brew install galfrevn/blossom/blossom";

export const latestVersion = "0.1.0";

type SurfaceAction =
  | { kind: "link"; label: string; href: string; glyph: string }
  | { kind: "command"; value: string }
  | { kind: "external"; label: string; href: string; glyph: string };

type Surface = {
  identifier: "desktop" | "terminal" | "ecosystem";
  title: string;
  description: string;
  backdrop: "sand" | "sage" | "stone";
  action: SurfaceAction;
};

export const surfaces: readonly Surface[] = [
  {
    identifier: "desktop",
    title: "Desktop",
    description:
      "Answer your agents from the notch, peek at every session, and keep your editor in focus. Linux and Windows are next.",
    backdrop: "sand",
    action: { kind: "link", label: "Download for macOS", href: "#releases", glyph: "⤓" },
  },
  {
    identifier: "terminal",
    title: "Terminal",
    description:
      "Install via Homebrew and connect your coding agents automatically through local hooks.",
    backdrop: "sage",
    action: { kind: "command", value: brewInstallCommand },
  },
  {
    identifier: "ecosystem",
    title: "Adapters & Plugins",
    description:
      "28+ included agent adapters plus sandboxed Rust, AssemblyScript, and JavaScript plugins.",
    backdrop: "stone",
    action: { kind: "external", label: "Explore on GitHub", href: repository, glyph: "↗" },
  },
];

type ReleaseLink = {
  label: string;
  href: string;
  glyph: string;
};

type ReleaseGroup = {
  title: string;
  links: readonly ReleaseLink[];
};

type Release = {
  version: string;
  badge?: string;
  groups: readonly ReleaseGroup[];
};

export const releases: readonly Release[] = [
  {
    version: latestVersion,
    badge: "Latest",
    groups: [
      {
        title: "macOS",
        links: [
          {
            label: "Mac (Apple silicon ZIP)",
            href: `${repository}/releases/latest`,
            glyph: "⤓",
          },
          { label: "All releases", href: `${repository}/releases`, glyph: "↗" },
          {
            label: "System requirements (macOS 14+)",
            href: documentation("installation.md"),
            glyph: "→",
          },
        ],
      },
      {
        title: "Homebrew",
        links: [
          { label: "Install cask (brew install)", href: "#surfaces", glyph: "⤓" },
          {
            label: "Tap and cask",
            href: documentation("roadmap/distribution.md"),
            glyph: "→",
          },
          {
            label: "Self-update feed (Sparkle)",
            href: documentation("installation.md"),
            glyph: "→",
          },
        ],
      },
      {
        title: "Build and catalog",
        links: [
          { label: "Source code (GitHub)", href: repository, glyph: "↗" },
          {
            label: "Plugin catalog index",
            href: documentation("decisions/catalog.md"),
            glyph: "→",
          },
          {
            label: "Verify signatures",
            href: documentation("decisions/signing.md"),
            glyph: "→",
          },
        ],
      },
    ],
  },
  {
    version: "main",
    badge: "Development",
    groups: [
      {
        title: "Build from source",
        links: [
          { label: "Clone the repository (git clone)", href: repository, glyph: "↗" },
          {
            label: "Bootstrap the toolchain (bun install)",
            href: documentation("contributing.md"),
            glyph: "→",
          },
          {
            label: "Build every workspace (bun run build)",
            href: documentation("contributing.md"),
            glyph: "→",
          },
        ],
      },
      {
        title: "Run and check",
        links: [
          {
            label: "Development build (bun run dev)",
            href: documentation("contributing.md"),
            glyph: "→",
          },
          {
            label: "Self-test a built app (--selftest)",
            href: documentation("architecture/pipeline.md"),
            glyph: "→",
          },
          {
            label: "Landing page (bun run landing)",
            href: documentation("decisions/landing.md"),
            glyph: "→",
          },
        ],
      },
      {
        title: "Adapters and plugins",
        links: [
          {
            label: "Write an adapter",
            href: documentation("architecture/adapters.md"),
            glyph: "→",
          },
          { label: "Write a plugin", href: documentation("plugins.md"), glyph: "→" },
          {
            label: "Plugin catalog index",
            href: documentation("decisions/catalog.md"),
            glyph: "→",
          },
        ],
      },
    ],
  },
];
