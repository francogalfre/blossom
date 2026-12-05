import Link from "next/link";
import { ButtonLink } from "@/components/ui/button";
import { documentation } from "@/lib/links";
import { highlights } from "./data";

export function HighlightsSection() {
  return (
    <section id="highlights" className="bg-surface px-5 py-16">
      <div className="mx-auto w-full max-w-site">
        <h2 className="mb-6 text-title text-ink">Recent highlights</h2>
        <div className="-mx-5 snap-x snap-mandatory overflow-x-auto scrollbare lg:mx-0 lg:overflow-visible">
          <div className="flex w-max gap-2.5 px-5 lg:grid lg:w-full lg:grid-cols-3 lg:px-0 xl:grid-cols-4">
            {highlights.map((highlight) => (
              <article
                key={highlight.title}
                className="w-[75vw] shrink-0 snap-start sm:w-[46vw] lg:w-auto"
              >
                <Link
                  href={highlight.href}
                  className="flex h-full flex-col rounded-card border border-line-subtle bg-card p-6 hover:bg-card-hover"
                >
                  <div className="flex items-center gap-2 text-body text-ink-mid">
                    <span>{highlight.date}</span>
                    <span aria-hidden="true">·</span>
                    <span>{highlight.category}</span>
                  </div>
                  <p className="mt-2 grow text-body text-ink text-pretty">{highlight.title}</p>
                  <div className="mt-6 flex items-center gap-2.5 text-small text-ink-secondary">
                    <span
                      aria-hidden="true"
                      className="grid size-6 place-items-center rounded-full border border-line bg-card-raised text-caption text-ink"
                    >
                      {highlight.initials}
                    </span>
                    <span>{highlight.author}</span>
                    <span aria-hidden="true">·</span>
                    <span>{highlight.readTime}</span>
                  </div>
                </Link>
              </article>
            ))}
          </div>
        </div>
        <div className="mt-6">
          <ButtonLink href={documentation("README.md")} variant="tertiary">
            Explore all documentation <span aria-hidden="true">→</span>
          </ButtonLink>
        </div>
      </div>
    </section>
  );
}
