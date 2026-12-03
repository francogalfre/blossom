import { Reveal } from "@/components/ui/reveal";
import { Scene } from "@/components/ui/scene";
import { repository } from "@/lib/links";
import { ClosingIsland } from "./island";

const button =
  "inline-flex h-11 items-center rounded-full px-5 text-button-small transition duration-200 ease-out hover:-translate-y-px active:translate-y-0 active:scale-97 hover:opacity-85";

export function ClosingSection() {
  return (
    <section id="closing" className="pb-16 sm:pb-24 lg:pb-32">
      <div className="mx-auto w-full max-w-5xl px-6">
        <Reveal from="grow">
          <Scene tone="bloom" seed={11}>
            <ClosingIsland />
            <div className="flex flex-col items-center gap-8 px-4 pt-8 pb-12 text-center text-white sm:px-6 sm:pt-12 sm:pb-16 lg:pt-16 lg:pb-24">
              <Reveal delay={0.12}>
                <h2 className="max-w-2xl text-display">Let your agents wait in the notch.</h2>
              </Reveal>
              <Reveal delay={0.2} className="flex flex-wrap justify-center gap-3">
                <a href="#install" className={`${button} bg-black text-white`}>
                  Get Blossom
                </a>
                <a href={repository} className={`${button} bg-white/85 text-black`}>
                  Star on GitHub
                </a>
              </Reveal>
            </div>
          </Scene>
        </Reveal>
      </div>
    </section>
  );
}
