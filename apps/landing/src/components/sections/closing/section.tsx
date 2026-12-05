import { ButtonLink } from "@/components/ui/button";
import { Reveal } from "@/components/ui/reveal";

export function ClosingSection() {
  return (
    <section className="bg-surface px-5 py-20 lg:py-28">
      <div className="mx-auto max-w-site text-center">
        <Reveal>
          <h2 className="mx-auto mb-6 text-closing text-balance text-ink sm:text-closing-large">
            Try Blossom now.
          </h2>
          <div className="flex justify-center">
            <ButtonLink href="/download" variant="download">
              Download for macOS{" "}
              <span data-slot="download-glyph" aria-hidden="true">
                ⤓
              </span>
            </ButtonLink>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
