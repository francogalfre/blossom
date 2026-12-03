import { Sprite } from "../_components/sprite";
import { documentation } from "../_links/repository";
import { block, lock, plug } from "../_sprites/icons";

const guides = [
  {
    title: "Protocol",
    body: "Write an adapter for any agent, in any language: versioned JSON-RPC 2.0 over stdio, one message per line.",
    href: documentation("architecture/protocol.md"),
    art: plug,
  },
  {
    title: "Plugins",
    body: "Add an indicator, commands and a panel with a module in Rust, AssemblyScript or JavaScript, from the template to settings.",
    href: documentation("plugins.md"),
    art: block,
  },
  {
    title: "Privacy",
    body: "No account, no telemetry, no server of its own. What Blossom reads, what it keeps and every connection it can make.",
    href: documentation("privacy.md"),
    art: lock,
  },
];

export function DeeperSection() {
  return (
    <section id="documentation" className="border-t border-line">
      <div className="mx-auto max-w-432">
        <h2 className="px-6 py-10 text-h3 lg:px-10 lg:py-16">Go deeper.</h2>
        <ul className="grid border-t border-line md:grid-cols-3 md:divide-x md:divide-line">
          {guides.map((guide) => (
            <li key={guide.title} className="max-md:border-b max-md:border-line">
              <a
                href={guide.href}
                className="flex h-full min-h-72 flex-col gap-4 p-6 transition-colors hover:bg-surface-secondary lg:p-10"
              >
                <Sprite art={guide.art} className="w-6" />
                <h3 className="text-h5">{guide.title}</h3>
                <p className="mt-auto max-w-sm text-body-base text-ink-muted">{guide.body}</p>
              </a>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
