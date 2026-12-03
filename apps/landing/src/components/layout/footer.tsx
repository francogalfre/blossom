import { documentation, file, repository } from "@/lib/links";
import { SchemeSwitcher } from "@/components/scheme/switcher";
import { bee } from "@/lib/sprites/bee";
import { crate } from "@/lib/sprites/crate";
import { silhouette } from "@/lib/sprites/mark";
import { Flipbook } from "@/components/ui/flipbook";
import { Sprite } from "@/components/ui/sprite";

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

const stripes = ["bg-bloom-300", "bg-bloom-400", "bg-bloom-500", "bg-bloom-700"];

export function Footer() {
  return (
    <footer className="border-t border-line">
      <div className="mx-auto grid max-w-432 border-b border-line md:grid-cols-3 md:divide-x md:divide-line">
        {columns.map((column) => (
          <div key={column.title} className="px-6 py-8 lg:px-10">
            <h2 className="text-body-small text-ink-faint">{column.title}</h2>
            <ul className="mt-4 flex flex-col gap-1.5 text-body-small">
              {column.links.map((link) => (
                <li key={link.label}>
                  <a href={link.href} className="transition-colors hover:text-ink-muted">
                    {link.label}
                  </a>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
      <div className="mx-auto grid max-w-432 items-end gap-6 px-6 pt-16 md:grid-cols-[1fr_auto_1fr] lg:px-10">
        <p className="max-w-xs text-body-small text-ink-muted md:pb-8">
          Blossom is open source, under the MIT license. The names of the tools it shows are
          trademarks of their holders, and Blossom is not affiliated with them.
        </p>
        <Sprite
          art={silhouette}
          className="w-24 justify-self-center text-surface-invert max-md:order-last lg:w-36"
        />
        <div className="md:justify-self-end md:pb-8">
          <SchemeSwitcher />
        </div>
      </div>
      <div aria-hidden="true" className="relative overflow-hidden">
        {stripes.map((stripe) => (
          <div key={stripe} className={`h-10 lg:h-16 ${stripe}`} />
        ))}
        <span className="absolute top-0 left-0 flex h-10 animate-fly items-end gap-3 [animation-delay:-12s] lg:h-16">
          <Sprite art={crate} className="w-6 lg:w-8" />
          <Sprite art={crate} className="w-8 lg:w-11" />
          <Sprite art={crate} className="w-5 lg:w-7" />
        </span>
        <span className="absolute bottom-12 left-0 animate-fly lg:bottom-20">
          <Flipbook frames={bee} className="w-8 animate-hover lg:w-10" />
        </span>
      </div>
    </footer>
  );
}
