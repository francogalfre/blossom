import Link from "next/link";
import { type Column } from "./links";

type FooterColumnProps = {
  column: Column;
};

export function FooterColumn({ column }: FooterColumnProps) {
  return (
    <div>
      <h3 className="mb-3 text-small text-ink-secondary">{column.title}</h3>
      <ul className="flex flex-col">
        {column.links.map((link) => (
          <li key={link.label}>
            {link.isExternal ? (
              <a
                href={link.href}
                target="_blank"
                rel="noopener noreferrer"
                className="group inline-block py-1 text-small text-ink hover:text-ink-secondary"
              >
                {link.label}
                <span
                  aria-hidden="true"
                  className="ml-1 inline-block opacity-0 transition-opacity group-hover:opacity-100"
                >
                  ↗
                </span>
              </a>
            ) : (
              <Link
                href={link.href}
                className="inline-block py-1 text-small text-ink hover:text-ink-secondary"
              >
                {link.label}
              </Link>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
