import { ButtonLink } from "@/components/ui/button";
import { Command } from "@/components/ui/command";
import { Frame } from "@/components/ui/frame";
import { surfaces } from "./data";
import { DesktopMockup, EcosystemMockup, TerminalMockup } from "./mockups";

const mockups = {
  desktop: DesktopMockup,
  terminal: TerminalMockup,
  ecosystem: EcosystemMockup,
};

export function SurfacesSection() {
  return (
    <section id="surfaces" className="bg-surface px-5 pt-24 pb-10 lg:pt-28">
      <div className="mx-auto w-full max-w-site">
        <div className="max-w-2xl">
          <h1 className="text-title text-ink">Use Blossom everywhere you work</h1>
          <p className="mt-1 text-title text-ink-secondary text-pretty">
            One native workspace for agents, terminals, and plugins.
          </p>
        </div>
        <div className="mt-8 grid grid-cols-1 gap-2.5 md:grid-cols-3">
          {surfaces.map((surface) => {
            const Mockup = mockups[surface.identifier];
            const { action } = surface;

            return (
              <article
                key={surface.identifier}
                className="flex h-full flex-col rounded-card border border-line-subtle bg-card p-6"
              >
                <Frame backdrop={surface.backdrop} className="mb-6 h-[300px]">
                  <Mockup />
                </Frame>
                <h2 className="text-lead text-ink">{surface.title}</h2>
                <p className="mt-1.5 mb-6 grow text-body text-ink-secondary text-pretty">
                  {surface.description}
                </p>
                {action.kind === "command" ? (
                  <Command value={action.value} className="w-full" />
                ) : (
                  <ButtonLink
                    href={action.href}
                    variant={surface.identifier === "desktop" ? "download" : "primary"}
                    external={action.kind === "external"}
                    className="self-start"
                  >
                    {action.label}
                    <span
                      data-slot={surface.identifier === "desktop" ? "download-glyph" : undefined}
                      aria-hidden="true"
                    >
                      {action.glyph}
                    </span>
                  </ButtonLink>
                )}
              </article>
            );
          })}
        </div>
      </div>
    </section>
  );
}
