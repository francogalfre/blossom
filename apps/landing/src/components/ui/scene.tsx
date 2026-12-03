import Image from "next/image";
import type { ReactNode } from "react";
import { Checker, type Pattern } from "./checker";

const tones: Record<
  "bloom" | "rose" | "sun" | "sky" | "mint" | "violet",
  { solid: string; tint: string; pattern: Pattern }
> = {
  bloom: { solid: "bg-bloom-500", tint: "bg-bloom-500/25", pattern: "fine" },
  rose: { solid: "bg-bloom-500", tint: "bg-bloom-500/45", pattern: "blocks" },
  sun: { solid: "bg-sun-500", tint: "bg-sun-500/25", pattern: "fine" },
  sky: { solid: "bg-sky-500", tint: "bg-sky-500/20", pattern: "fine" },
  mint: { solid: "bg-mint-500", tint: "bg-mint-500/20", pattern: "fine" },
  violet: { solid: "bg-violet-500", tint: "bg-violet-500/15", pattern: "fine" },
};

export type Tone = keyof typeof tones;

type Backdrop = "arch";

type SceneProps = {
  tone: Tone;
  backdrop?: Backdrop;
  seed?: number;
  children: ReactNode;
  className?: string;
};

export function Scene({ tone, backdrop, seed = 1, children, className }: SceneProps) {
  const { solid, tint, pattern } = tones[tone];

  return (
    <div className={`relative isolate overflow-hidden rounded-3xl ${className ?? ""}`}>
      <div aria-hidden="true" className="absolute inset-0 -z-10">
        {backdrop === undefined ? (
          <div className={`size-full ${solid}`} />
        ) : (
          <>
            <Image
              src={`/media/${backdrop}.png`}
              alt=""
              fill
              unoptimized
              className="object-cover [image-rendering:pixelated]"
            />
            <span className={`absolute inset-0 ${tint}`} />
          </>
        )}
        <Checker seed={seed} pattern={pattern} />
      </div>
      {children}
    </div>
  );
}
