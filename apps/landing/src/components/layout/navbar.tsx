import { repository } from "@/lib/links";
import { chevron } from "@/lib/sprites/icons";
import { mark } from "@/lib/sprites/mark";
import { Sprite } from "@/components/ui/sprite";

const sections = [
  { label: "Features", href: "#features" },
  { label: "Agents", href: "#agents" },
  { label: "Install", href: "#install" },
  { label: "Documentation", href: "#documentation" },
];

const cell = "items-center px-4 text-button-large transition-colors hover:bg-surface-secondary";

export function Navbar() {
  return (
    <header className="fixed inset-x-0 top-0 z-50 border-b border-line bg-surface">
      <nav
        aria-label="Main"
        className="mx-auto flex h-(--navigation-height) max-w-432 divide-x divide-line 2xl:border-x 2xl:border-line"
      >
        <a
          href="#top"
          className="flex w-30 shrink-0 items-center justify-center gap-2 transition-colors hover:bg-surface-secondary"
        >
          <Sprite art={mark} className="w-5" />
          <span className="text-xl font-medium tracking-tight">Blossom</span>
        </a>
        {sections.map((section) => (
          <a key={section.href} href={section.href} className={`hidden lg:flex ${cell}`}>
            {section.label}
          </a>
        ))}
        <span className="flex-1" />
        <a href={repository} className={`flex ${cell}`}>
          GitHub
        </a>
        <a href="#install" className={`flex gap-3 ${cell}`}>
          Get Blossom
          <Sprite art={chevron} className="w-1.5 rotate-90" />
        </a>
      </nav>
    </header>
  );
}
