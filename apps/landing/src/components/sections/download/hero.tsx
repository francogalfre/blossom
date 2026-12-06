import Image from "next/image";
import { ButtonLink } from "@/components/ui/button";
import { Headline } from "@/components/ui/headline";
import type { Release } from "@/lib/github";
import { repository } from "@/lib/links";

const dateFormat = new Intl.DateTimeFormat("en", {
  month: "long",
  day: "numeric",
  year: "numeric",
  timeZone: "UTC",
});

export function DownloadHero({ release }: { release: Release | undefined }) {
  return (
    <section className="bg-surface px-5 pt-24 pb-10 lg:pt-28">
      <div className="mx-auto w-full max-w-site">
        <div className="mb-9 max-w-[42rem]">
          <p className="mb-4 flex animate-rise items-center gap-2 text-small text-ink-secondary">
            <span className="size-1.5 animate-pulse rounded-full bg-accent" />
            {release
              ? `Blossom ${release.version} · released ${dateFormat.format(new Date(release.publishedAt))}`
              : "Pre-release · the first release is on its way"}
          </p>
          <Headline text="Blossom for Mac." className="mb-3 text-hero text-balance text-ink" />
          <p className="mb-6 max-w-[36rem] animate-rise text-body text-ink-secondary text-pretty">
            Free and open source, for Apple silicon and macOS 14 or later.{" "}
            {release
              ? "Install it with Homebrew or download it, and it updates itself from then on."
              : "Until the first release is out, build it from source in a few commands."}
          </p>
          <div className="flex animate-rise-later flex-wrap items-center gap-2.5">
            <ButtonLink
              href={release ? (release.archive?.url ?? release.page) : "#source"}
              variant="download"
            >
              {release ? `Download ${release.version}` : "Build from source"}
              <span data-slot="download-glyph" aria-hidden="true">
                ⤓
              </span>
            </ButtonLink>
            <ButtonLink
              href={release?.page ?? `${repository}/releases`}
              variant="secondary"
              external
            >
              {release ? "Release notes" : "Follow the releases"}
              <span aria-hidden="true">↗</span>
            </ButtonLink>
          </div>
        </div>
        <div className="rounded-card border border-line-subtle bg-card p-2.5">
          <div className="relative h-56 overflow-hidden rounded-panel sm:h-80 lg:h-[26rem]">
            <Image
              src="/docs/installation.jpg"
              alt="A box opened, a cherry branch rising out of it, its petals drifting toward a laptop."
              fill
              priority
              sizes="(min-width: 1280px) 1280px, 100vw"
              className="object-cover object-[50%_62%]"
            />
          </div>
        </div>
      </div>
    </section>
  );
}
