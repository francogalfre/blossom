import { Reveal } from "@/components/ui/reveal";
import { checkIncludedAdapters } from "@/lib/data/included";
import { AgentsDemo } from "./demo";

export function AgentsSection() {
  checkIncludedAdapters();

  return (
    <section id="agents" className="py-16 sm:py-24 lg:py-40">
      <div className="mx-auto flex w-full max-w-5xl flex-col gap-10 px-6 sm:gap-16">
        <Reveal className="flex flex-col gap-6 md:flex-row md:items-end md:justify-between">
          <h2 className="max-w-md text-h3">Bring the agents you already use.</h2>
          <p className="max-w-xs text-body-base text-ink-muted">
            Blossom connects them with a click. Pick one and watch what it does.
          </p>
        </Reveal>
        <Reveal from="grow" delay={0.08}>
          <AgentsDemo />
        </Reveal>
      </div>
    </section>
  );
}
