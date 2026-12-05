import { documentation } from "@/lib/links";

export type Highlight = {
  date: string;
  category: string;
  title: string;
  author: string;
  initials: string;
  readTime: string;
  href: string;
};

export const highlights: readonly Highlight[] = [
  {
    date: "Nov 2026",
    category: "Architecture",
    title: "Why Blossom keeps every business rule in Rust",
    author: "Blossom Team",
    initials: "BT",
    readTime: "4 min read",
    href: documentation("architecture/protocol.md"),
  },
  {
    date: "Nov 2026",
    category: "Plugins",
    title: "Sandboxed WASM and QuickJS plugins with zero network by default",
    author: "Blossom Team",
    initials: "BT",
    readTime: "5 min read",
    href: documentation("decisions/javascript.md"),
  },
  {
    date: "Oct 2026",
    category: "Agents",
    title: "Connecting 28 coding agents without forking their hooks",
    author: "Blossom Team",
    initials: "BT",
    readTime: "6 min read",
    href: documentation("decisions/connecting.md"),
  },
  {
    date: "Oct 2026",
    category: "Security",
    title: "A signed catalog for adapters and plugins on GitHub Pages",
    author: "Blossom Team",
    initials: "BT",
    readTime: "3 min read",
    href: documentation("decisions/catalog.md"),
  },
];
