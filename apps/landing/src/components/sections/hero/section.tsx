import { ButtonLink } from "@/components/ui/button";
import { Frame } from "@/components/ui/frame";
import { repository } from "@/lib/links";
import { HeroHeadline } from "./headline";
import { HeroMockup } from "./mockup";

export function HeroSection() {
  return (
    <section className="bg-surface px-5 pt-24 pb-16 lg:pt-28">
      <div className="mx-auto w-full max-w-site">
        <div className="mb-9 max-w-[42rem] text-left">
          <HeroHeadline
            text="Blossom is your control center for AI coding agents in the MacBook notch."
            className="mb-5 text-hero text-balance text-ink"
          />
          <div className="flex flex-wrap items-center gap-2.5">
            <ButtonLink href="/download" variant="download">
              Download for macOS
              <span data-slot="download-glyph" aria-hidden="true">
                ⤓
              </span>
            </ButtonLink>
            <ButtonLink href={repository} variant="secondary" external>
              Explore on GitHub
              <span aria-hidden="true">→</span>
            </ButtonLink>
          </div>
        </div>
        <Frame backdrop="sand" className="min-h-[460px] sm:min-h-[580px] lg:min-h-[680px]">
          <HeroMockup />
        </Frame>
      </div>
    </section>
  );
}
