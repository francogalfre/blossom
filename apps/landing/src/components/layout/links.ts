import { documentation, file, repository } from "@/lib/links";
import { author } from "@/lib/seo/site";

export type NavigationLink = {
  label: string;
  href: string;
  isExternal: boolean;
};

type NavigationEntry =
  | {
      kind: "link";
      label: string;
      href: string;
      isExternal: boolean;
    }
  | {
      kind: "group";
      label: string;
      columns: 1 | 2;
      links: readonly NavigationLink[];
    };

export type Column = {
  title: string;
  links: readonly NavigationLink[];
};

export const navigation: readonly NavigationEntry[] = [
  {
    kind: "group",
    label: "Agents",
    columns: 1,
    links: [
      { label: "Supported agents", href: "/#logos", isExternal: false },
      { label: "Multi-agent sessions", href: "/#sessions", isExternal: false },
      { label: "Adapters", href: "/docs/adapters", isExternal: false },
      {
        label: "Acting & hooks",
        href: documentation("decisions/acting.md"),
        isExternal: false,
      },
      {
        label: "Protocol spec",
        href: documentation("architecture/protocol.md"),
        isExternal: false,
      },
    ],
  },
  {
    kind: "group",
    label: "Product",
    columns: 1,
    links: [
      { label: "Permission requests", href: "/#requests", isExternal: false },
      { label: "Terminal & hooks", href: "/#terminal", isExternal: false },
      { label: "Sandboxed plugins", href: "/#plugins", isExternal: false },
      { label: "macOS craft", href: "/#frontier", isExternal: false },
      { label: "Download", href: "/download", isExternal: false },
    ],
  },
  { kind: "link", label: "Changelog", href: "/#changelog", isExternal: false },
  {
    kind: "link",
    label: "Docs",
    href: documentation("README.md"),
    isExternal: false,
  },
  {
    kind: "group",
    label: "Resources",
    columns: 2,
    links: [
      { label: "Changelog", href: "/#changelog", isExternal: false },
      { label: "Highlights", href: "/#highlights", isExternal: false },
      { label: "Plugin guide", href: documentation("plugins.md"), isExternal: false },
      {
        label: "Roadmap",
        href: documentation("roadmap/README.md"),
        isExternal: false,
      },
      {
        label: "Contributing",
        href: documentation("contributing.md"),
        isExternal: false,
      },
      { label: "Privacy", href: documentation("privacy.md"), isExternal: false },
      { label: "GitHub", href: repository, isExternal: true },
      { label: "Download", href: "/download", isExternal: false },
    ],
  },
];

export const footerColumns: readonly Column[] = [
  {
    title: "Product",
    links: [
      { label: "Permission requests", href: "/#requests", isExternal: false },
      { label: "Terminal & hooks", href: "/#terminal", isExternal: false },
      { label: "Sandboxed plugins", href: "/#plugins", isExternal: false },
      { label: "macOS craft", href: "/#frontier", isExternal: false },
      { label: "Highlights", href: "/#highlights", isExternal: false },
      { label: "Download", href: "/download", isExternal: false },
    ],
  },
  {
    title: "Agents",
    links: [
      { label: "Supported agents", href: "/#logos", isExternal: false },
      { label: "Multi-agent sessions", href: "/#sessions", isExternal: false },
      {
        label: "Acting & hooks",
        href: documentation("decisions/acting.md"),
        isExternal: false,
      },
      {
        label: "Connecting adapters",
        href: documentation("decisions/connecting.md"),
        isExternal: false,
      },
      {
        label: "Protocol spec",
        href: documentation("architecture/protocol.md"),
        isExternal: false,
      },
    ],
  },
  {
    title: "Developers",
    links: [
      { label: "Plugin guide", href: documentation("plugins.md"), isExternal: false },
      {
        label: "Plugin architecture",
        href: documentation("architecture/plugins.md"),
        isExternal: false,
      },
      {
        label: "JavaScript plugins",
        href: documentation("decisions/javascript.md"),
        isExternal: false,
      },
      {
        label: "Adapter architecture",
        href: documentation("architecture/adapters.md"),
        isExternal: false,
      },
      {
        label: "Contributing",
        href: documentation("contributing.md"),
        isExternal: false,
      },
    ],
  },
  {
    title: "Project",
    links: [
      { label: "Documentation", href: documentation("README.md"), isExternal: false },
      { label: "Changelog", href: documentation("changelog.md"), isExternal: false },
      {
        label: "Roadmap",
        href: documentation("roadmap/README.md"),
        isExternal: false,
      },
      { label: "Privacy", href: documentation("privacy.md"), isExternal: false },
      { label: "License", href: file("LICENSE"), isExternal: true },
      { label: "Trademarks", href: documentation("trademarks.md"), isExternal: false },
    ],
  },
  {
    title: "Connect",
    links: [
      { label: "GitHub", href: repository, isExternal: true },
      { label: "Issues", href: `${repository}/issues`, isExternal: true },
      { label: "X", href: author.url, isExternal: true },
    ],
  },
];
