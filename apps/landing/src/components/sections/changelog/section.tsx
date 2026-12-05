import Link from "next/link";
import { ButtonLink } from "@/components/ui/button";
import { documentation } from "@/lib/links";
import { entries } from "./data";

export function ChangelogSection() {
  return (
    <section id="changelog" className="bg-surface px-5 py-16">
      <div className="mx-auto w-full max-w-site">
        <h2 className="mb-6 text-title text-ink">Changelog</h2>
        <div className="-mx-5 snap-x snap-mandatory overflow-x-auto scrollbare lg:mx-0 lg:overflow-visible">
          <div className="flex w-max gap-2.5 px-5 lg:grid lg:w-full lg:grid-cols-3 lg:px-0 xl:grid-cols-4">
            {entries.map((entry) => (
              <article
                key={entry.title}
                className="flex h-full w-[75vw] shrink-0 snap-start flex-col sm:w-[46vw] lg:w-auto"
              >
                <Link
                  href={entry.href}
                  className="flex h-full grow flex-col gap-2 rounded-card border border-line-subtle bg-card p-6 pb-8 hover:bg-card-hover"
                >
                  <time dateTime={entry.dateTime} className="text-body text-ink-mid">
                    {entry.date}
                  </time>
                  <p className="text-body text-ink">{entry.title}</p>
                </Link>
              </article>
            ))}
          </div>
        </div>
        <div className="mt-6">
          <ButtonLink href={documentation("changelog.md")} variant="tertiary">
            See what's new in Blossom <span aria-hidden="true">→</span>
          </ButtonLink>
        </div>
      </div>
    </section>
  );
}
