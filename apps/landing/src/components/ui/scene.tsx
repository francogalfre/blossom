import type { ReactNode } from "react";
import { Checker, type Pattern } from "./checker";

const tones: Record<
  "bloom" | "rose" | "sky" | "mint" | "violet",
  { solid: string; tint: string; pattern: Pattern }
> = {
  bloom: { solid: "bg-bloom-500", tint: "bg-bloom-500/25", pattern: "fine" },
  rose: { solid: "bg-bloom-500", tint: "bg-bloom-500/45", pattern: "blocks" },
  sky: { solid: "bg-sky-500", tint: "bg-sky-500/20", pattern: "fine" },
  mint: { solid: "bg-mint-500", tint: "bg-mint-500/20", pattern: "fine" },
  violet: { solid: "bg-violet-500", tint: "bg-violet-500/15", pattern: "fine" },
};

export type Tone = keyof typeof tones;

export type Backdrop = "arch";

export function Scene({
  tone,
  backdrop,
  seed = 1,
  children,
  className,
}: {
  tone: Tone;
  backdrop?: Backdrop;
  seed?: number;
  children: ReactNode;
  className?: string;
}) {
  return (
    <div className={`relative isolate overflow-hidden rounded-3xl ${className ?? ""}`}>
      <div aria-hidden="true" className="absolute inset-0 -z-10">
        {backdrop === undefined ? (
          <div className={`size-full ${tones[tone].solid}`} />
        ) : (
          <>
            <img
              src={`/media/${backdrop}.png`}
              alt=""
              loading="lazy"
              className="size-full object-cover [image-rendering:pixelated]"
            />
            <span className={`absolute inset-0 ${tones[tone].tint}`} />
          </>
        )}
        <Checker seed={seed} pattern={tones[tone].pattern} />
      </div>
      {children}
    </div>
  );
}
