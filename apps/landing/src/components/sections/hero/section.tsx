import { ButtonLink } from "@/components/ui/button";
import { Flipbook } from "@/components/ui/flipbook";
import { Sprite } from "@/components/ui/sprite";
import { repository } from "@/lib/links";
import { flower } from "@/lib/sprites/flower";
import { mark } from "@/lib/sprites/mark";
import { NamedAgents } from "./agents";
import { DemoPlayer } from "./player";

export function HeroSection() {
  return (
    <section
      id="top"
      className="mx-auto w-full max-w-5xl px-6 pt-12 pb-16 sm:pt-20 sm:pb-24 lg:pt-[24svh] lg:pb-32"
    >
      <div className="flex flex-col gap-8 lg:flex-row lg:items-end lg:justify-between">
        <h1 className="animate-lift text-display [animation-delay:80ms]">
          They ask.{" "}
          <Flipbook frames={flower} className="w-[0.8em] -translate-y-[0.08em] align-middle" />
          <br />
          You keep typing.
        </h1>
        <div className="flex max-w-sm animate-rise flex-col items-start gap-6 [animation-delay:160ms]">
          <p className="text-body-base text-ink-muted">
            <NamedAgents /> and your CI wait in the MacBook notch until you are ready to answer.
          </p>
          <div className="flex flex-wrap items-center gap-2 sm:gap-3">
            <ButtonLink
              href="#install"
              variant="primary"
              leading={<Sprite art={mark} className="w-4" />}
            >
              Get Blossom
            </ButtonLink>
            <ButtonLink href={repository} variant="secondary">
              Star on GitHub
            </ButtonLink>
          </div>
        </div>
      </div>
      <div className="mt-10 animate-zoom overflow-hidden rounded-2xl [animation-delay:220ms] sm:mt-12 sm:rounded-4xl lg:mt-16">
        <DemoPlayer />
      </div>
    </section>
  );
}
