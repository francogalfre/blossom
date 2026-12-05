import { documentation } from "@/lib/links";

export type ChangelogEntry = {
  date: string;
  dateTime: string;
  title: string;
  href: string;
};

export const entries: readonly ChangelogEntry[] = [
  {
    date: "Dec 2026",
    dateTime: "2026-12-01",
    title: "Act on Claude Code & OpenCode from the Notch",
    href: documentation("changelog.md"),
  },
  {
    date: "Nov 2026",
    dateTime: "2026-11-18",
    title: "Git Worktree Sessions & Unified Attention Inbox",
    href: documentation("changelog.md"),
  },
  {
    date: "Nov 2026",
    dateTime: "2026-11-04",
    title: "QuickJS, Rust & AssemblyScript Plugin SDKs",
    href: documentation("changelog.md"),
  },
  {
    date: "Oct 2026",
    dateTime: "2026-10-20",
    title: "28 Included Adapters & Signed Catalog",
    href: documentation("changelog.md"),
  },
];
