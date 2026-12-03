import { Reveal } from "@/components/ui/reveal";

export type Column = {
  title: string;
  links: readonly { label: string; href: string }[];
};

type FooterColumnProps = {
  column: Column;
  delay: number;
};

export function FooterColumn({ column, delay }: FooterColumnProps) {
  return (
    <Reveal delay={delay}>
      <h2 className="text-body-small text-ink-faint">{column.title}</h2>
      <ul className="mt-4 flex flex-col gap-1.5 text-body-small pointer-coarse:mt-1 pointer-coarse:gap-0">
        {column.links.map((link) => (
          <li key={link.label}>
            <a
              href={link.href}
              className="inline-block transition duration-200 hover:translate-x-1 hover:text-ink-muted pointer-coarse:py-3"
            >
              {link.label}
            </a>
          </li>
        ))}
      </ul>
    </Reveal>
  );
}
