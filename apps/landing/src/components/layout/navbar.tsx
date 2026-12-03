import { ButtonLink } from "@/components/ui/button";
import { Reveal } from "@/components/ui/reveal";
import { Sprite } from "@/components/ui/sprite";
import { repository } from "@/lib/links";
import { mark } from "@/lib/sprites/mark";

const links = [
  { label: "Features", href: "#features" },
  { label: "Install", href: "#install" },
  { label: "FAQ", href: "#questions" },
  { label: "GitHub", href: repository },
];

export function Navbar() {
  return (
    <header className="px-6 pt-4">
      <Reveal from="above">
        <nav aria-label="Main" className="mx-auto flex h-16 w-full max-w-5xl items-center gap-1">
          <a href="#top" className="group flex items-center gap-2">
            <Sprite art={mark} className="w-5 transition duration-300 group-hover:rotate-12" />
            <span className="text-body-base font-medium tracking-tight">Blossom</span>
          </a>
          <span className="flex-1" />
          {links.map((link) => (
            <a
              key={link.label}
              href={link.href}
              className="hidden rounded-full px-3.5 py-2 text-button-small text-ink transition duration-200 hover:bg-surface-secondary sm:block"
            >
              {link.label}
            </a>
          ))}
          <span className="ml-2">
            <ButtonLink href="#install" variant="primary">
              Get Blossom
            </ButtonLink>
          </span>
        </nav>
      </Reveal>
    </header>
  );
}
