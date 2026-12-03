import { documentation, file, repository } from "@/lib/links";
import { author } from "@/lib/seo/site";
import { SchemeSwitcher } from "@/components/scheme/switcher";
import { mark } from "@/lib/sprites/mark";
import { Sprite } from "@/components/ui/sprite";
import { Reveal } from "@/components/ui/reveal";
import { Garden } from "./garden";

const columns = [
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
      <div className="mx-auto grid w-full max-w-5xl gap-10 px-6 py-16 md:grid-cols-[1.4fr_repeat(3,1fr)]">
        <Reveal className="flex flex-col items-start gap-4">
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
        {columns.map((column, index) => (
          <Reveal key={column.title} delay={(index + 1) * 0.05}>
            <h2 className="text-body-small text-ink-faint">{column.title}</h2>
            <ul className="mt-4 flex flex-col gap-1.5 text-body-small">
              {column.links.map((link) => (
                <li key={link.label}>
                  <a
                    href={link.href}
                    className="inline-block transition duration-200 hover:translate-x-1 hover:text-ink-muted"
                  >
                    {link.label}
                  </a>
                </li>
              ))}
            </ul>
          </Reveal>
        ))}
      </div>
      <Reveal delay={0.06}>
        <Garden />
      </Reveal>
    </footer>
  );
}
