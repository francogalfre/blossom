import type { ReactNode } from "react";
import { Reveal } from "@/components/ui/reveal";
import { Scene, type Tone } from "@/components/ui/scene";

const sizes = {
  short: "h-76",
  tall: "h-108",
};

type FeatureCardProps = {
  identifier: string;
  size: keyof typeof sizes;
  title: string;
  body: string;
  tone: Tone;
  seed: number;
  delay: number;
  children: ReactNode;
};

export function FeatureCard({
  identifier,
  size,
  title,
  body,
  tone,
  seed,
  delay,
  children,
}: FeatureCardProps) {
  return (
    <Reveal from="grow" delay={delay} className="min-w-0">
      <article id={identifier} className="rounded-4xl bg-surface-secondary p-2 sm:p-3">
        <div className="px-4 pt-4 pb-5 sm:px-5">
          <h3 className="text-h6 font-medium">{title}</h3>
          <p className="mt-1 text-body-base text-ink-muted md:min-h-18 lg:min-h-12">{body}</p>
        </div>
        <Scene tone={tone} seed={seed} className={`px-2 sm:px-3 ${sizes[size]}`}>
          {children}
        </Scene>
      </article>
    </Reveal>
  );
}
