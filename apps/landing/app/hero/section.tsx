import { Flipbook } from "../_components/flipbook";
import { Sprite } from "../_components/sprite";
import { flower } from "../_sprites/flower";
import { chevron } from "../_sprites/icons";
import { mark } from "../_sprites/mark";
import { HeroAnimation } from "./_components/animation";

const word = "inline-block animate-rise";

export function HeroSection() {
  return (
    <section id="top" className="relative overflow-hidden">
      <div className="relative mx-auto flex h-160 max-w-432 flex-col items-center justify-center gap-4 border-x border-line pt-(--navigation-height) md:min-h-[calc(100dvh-12.5rem)]">
        <HeroAnimation />
        <h1 className="relative z-10 px-4 text-center text-display lg:px-10">
          <span className="sr-only">Blossom is the notch for devs.</span>
          <span aria-hidden="true" className="stagger block">
            <span className={word}>Blossom</span>{" "}
            <Flipbook
              frames={flower}
              className={`${word} w-[0.8em] -translate-y-[0.08em] align-middle`}
            />{" "}
            <span className={word}>is the</span>
            <br />
            <span className={word}>notch</span> <span className={word}>for</span>{" "}
            <span className={word}>devs.</span>
          </span>
        </h1>
        <a
          href="#install"
          className="relative z-10 flex items-center gap-3 rounded-xl border border-line bg-surface p-1 pr-3 transition-colors hover:bg-surface-secondary lg:absolute lg:bottom-10"
        >
          <span className="grid size-10 place-content-center rounded-lg border border-surface bg-black">
            <Sprite art={mark} className="w-5" />
          </span>
          <span className="text-h6">Blossom for macOS</span>
          <Sprite art={chevron} className="w-1.5" />
        </a>
      </div>
    </section>
  );
}
