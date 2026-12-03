import { SchemeSwitcher } from "@/components/scheme/switcher";
import { Reveal } from "@/components/ui/reveal";
import { Sprite } from "@/components/ui/sprite";
import { documentation, file, repository } from "@/lib/links";
import { author } from "@/lib/seo/site";
import { mark } from "@/lib/sprites/mark";
import { FooterColumn, type Column } from "./column";
import { Garden } from "./garden";

const columns: readonly Column[] = [
  {
    title: "Blossom",
    links: [
      { label: "Features", href: "#features" },
      { label: "Agents", href: "#agents" },
      { label: "Install", href: "#install" },
      { label: "Changelog", href: documentation("changelog.md") },
    ],
  },
  {
    title: "Build with it",
    links: [
      { label: "Protocol", href: documentation("architecture/protocol.md") },
      { label: "Plugin guide", href: documentation("plugins.md") },
      { label: "Roadmap", href: documentation("roadmap/README.md") },
      { label: "Contributing", href: documentation("contributing.md") },
    ],
  },
  {
    title: "Project",
    links: [
      { label: "GitHub", href: repository },
      { label: "License", href: file("LICENSE") },
      { label: "Privacy", href: documentation("privacy.md") },
      { label: "Trademarks", href: documentation("trademarks.md") },
    ],
  },
];

export function Footer() {
  return (
    <footer>
      <div className="mx-auto grid w-full max-w-5xl grid-cols-2 gap-x-6 gap-y-10 px-6 py-16 md:grid-cols-[1.4fr_repeat(3,1fr)]">
        <Reveal className="col-span-2 flex flex-col items-start gap-4 md:col-span-1">
          <span className="flex items-center gap-2">
            <Sprite art={mark} className="w-5" />
            <span className="text-xl font-medium tracking-tight">Blossom</span>
          </span>
          <p className="max-w-xs text-body-small text-ink-muted">
            Open source under the MIT license.
          </p>
          <SchemeSwitcher />
          <p className="text-eyebrow text-ink-faint">
            Made by{" "}
            <a href={author.url} className="text-ink-muted underline hover:text-ink">
              {author.name}
            </a>
          </p>
        </Reveal>
        <nav aria-label="Footer" className="contents">
          {columns.map((column, index) => (
            <FooterColumn key={column.title} column={column} delay={(index + 1) * 0.05} />
          ))}
        </nav>
      </div>
      <Reveal delay={0.06}>
        <Garden />
      </Reveal>
    </footer>
  );
}
