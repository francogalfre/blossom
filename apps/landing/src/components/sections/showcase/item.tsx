import { ButtonLink } from "@/components/ui/button";
import { Command } from "@/components/ui/command";
import { Frame } from "@/components/ui/frame";
import { Reveal } from "@/components/ui/reveal";
import type { Showcase } from "./data";
import { ShowcaseMockup } from "./mockups";

type ShowcaseItemProps = {
  showcase: Showcase;
};

export function ShowcaseItem({ showcase }: ShowcaseItemProps) {
  const textColumnClasses = showcase.reversed
    ? "lg:col-span-8 lg:order-2 lg:pl-8"
    : "lg:col-span-8 lg:pr-8";
  const mediaColumnClasses = showcase.reversed ? "lg:col-span-16 lg:order-1" : "lg:col-span-16";

  return (
    <Reveal>
      <section id={showcase.identifier} className="bg-surface px-5 py-6">
        <div className="mx-auto w-full max-w-site">
          <div className="rounded-card border border-line-subtle bg-card p-5 lg:p-7">
            <div className="grid grid-cols-1 gap-6 lg:grid-cols-24 lg:items-center lg:gap-4">
              <div className={textColumnClasses}>
                <h2 className="mb-3 text-title text-ink">{showcase.title}</h2>
                <p className="mb-5 text-body text-ink-secondary">{showcase.description}</p>
                {"link" in showcase ? (
                  <ButtonLink
                    href={showcase.link.href}
                    variant="tertiary"
                    external={showcase.link.external}
                  >
                    {showcase.link.label}
                    <span aria-hidden="true">→</span>
                  </ButtonLink>
                ) : (
                  <Command value={showcase.command} />
                )}
              </div>
              <div className={mediaColumnClasses}>
                <Frame
                  backdrop={showcase.backdrop}
                  className="min-h-[340px] sm:min-h-[440px] lg:min-h-[520px]"
                >
                  <ShowcaseMockup visual={showcase.visual} />
                </Frame>
              </div>
            </div>
          </div>
        </div>
      </section>
    </Reveal>
  );
}
