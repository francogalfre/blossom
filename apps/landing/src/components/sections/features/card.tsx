import { Reveal } from "@/components/ui/reveal";
import { Scene, type Tone } from "@/components/ui/scene";
import type { ReactNode } from "react";

export function FeatureCard({
  identifier,
  title,
  body,
  tone,
  seed,
  delay,
  children,
}: {
  identifier: string;
  title: string;
  body: string;
  tone: Tone;
  seed: number;
  delay: number;
  children: ReactNode;
}) {
  return (
    <Reveal from="grow" delay={delay} className="min-w-0">
      <article id={identifier} className="rounded-4xl bg-surface-secondary p-3">
        <div className="px-5 pt-5 pb-6">
          <h3 className="text-h6 font-medium">{title}</h3>
          <p className="mt-2 min-h-18 text-body-base text-ink-muted sm:min-h-12">{body}</p>
        </div>
        <Scene tone={tone} seed={seed} className="h-120 px-3 sm:px-4">
          {children}
        </Scene>
      </article>
    </Reveal>
  );
}
