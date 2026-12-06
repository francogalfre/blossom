import type { ReactNode } from "react";
import { ButtonLink } from "@/components/ui/button";
import { Command } from "@/components/ui/command";
import type { Release } from "@/lib/github";
import { repository } from "@/lib/links";
import { brewInstallCommand } from "./data";
import { ArchiveMockup, BrewMockup, SourceMockup } from "./mockups";

type Way = {
  identifier: string;
  title: string;
  description: string;
  isAvailable: boolean;
  backdrop: string;
  visual: ReactNode;
  action: ReactNode;
};

function megabytes(size: number): string {
  return `${Math.round(size / 100_000) / 10} MB`;
}

function waysFor(release: Release | undefined): readonly Way[] {
  const isReleased = release !== undefined;
  const ways: Way[] = [
    {
      identifier: "source",
      title: "Build from source",
      description:
        "Clone the repository and build it with Xcode 16, Bun and rustup. You get Blossom Development, which runs next to a released Blossom.",
      isAvailable: true,
      backdrop: "bg-clay",
      visual: <SourceMockup />,
      action: (
        <ButtonLink href={`${repository}#try-it`} variant="tertiary" external>
          Read the steps <span aria-hidden="true">→</span>
        </ButtonLink>
      ),
    },
    {
      identifier: "homebrew",
      title: "Homebrew",
      description:
        "One command adds the tap, installs Blossom in Applications and keeps it updated with the rest of your casks.",
      isAvailable: isReleased,
      backdrop: "bg-sage",
      visual: <BrewMockup />,
      action: <Command value={brewInstallCommand} className="w-full" />,
    },
    {
      identifier: "archive",
      title: "Download",
      description:
        "Every release attaches Blossom as a ZIP. Move Blossom.app to Applications before you open it; it updates itself from then on.",
      isAvailable: isReleased,
      backdrop: "bg-stone",
      visual: <ArchiveMockup />,
      action: release?.archive ? (
        <ButtonLink href={release.archive.url} variant="tertiary">
          {release.archive.name} · {megabytes(release.archive.size)}{" "}
          <span aria-hidden="true">⤓</span>
        </ButtonLink>
      ) : (
        <ButtonLink href={release?.page ?? `${repository}/releases`} variant="tertiary" external>
          Releases on GitHub <span aria-hidden="true">↗</span>
        </ButtonLink>
      ),
    },
  ];
  const [source, ...installers] = ways;
  return isReleased && source ? [...installers, source] : ways;
}

export function WaysSection({ release }: { release: Release | undefined }) {
  return (
    <section id="ways" className="bg-surface px-5 py-16">
      <div className="mx-auto w-full max-w-site">
        <h2 className="mb-8 max-w-[30rem] text-display text-balance text-ink">
          Three ways onto your Mac
        </h2>
        <div className="grid grid-cols-1 gap-2.5 lg:grid-cols-3">
          {waysFor(release).map((way) => (
            <article
              key={way.identifier}
              id={way.identifier}
              className="flex scroll-mt-24 flex-col overflow-hidden rounded-card border border-line-subtle bg-card transition-colors hover:border-line"
            >
              <div
                className={`m-2 mb-0 flex min-h-[17rem] items-center rounded-panel p-5 ${way.backdrop}`}
              >
                {way.visual}
              </div>
              <div className="flex grow flex-col gap-1.5 p-6">
                <div className="flex items-center justify-between gap-3">
                  <h3 className="text-lead text-ink">{way.title}</h3>
                  {release === undefined ? (
                    <span
                      className={`shrink-0 rounded-full border px-2 py-0.5 text-caption ${way.isAvailable ? "border-accent text-accent" : "border-line-strong text-ink-secondary"}`}
                    >
                      {way.isAvailable ? "Today" : "From the first release"}
                    </span>
                  ) : null}
                </div>
                <p className="text-body text-ink-secondary text-pretty">{way.description}</p>
                <div className="mt-auto pt-4">{way.action}</div>
              </div>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
