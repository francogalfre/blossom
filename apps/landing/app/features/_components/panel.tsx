import type { ReactNode } from "react";
import { Checker } from "../../_components/checker";

export type PanelTone = "bloom" | "sun" | "sky" | "mint" | "violet";

const tones: Record<PanelTone, string> = {
  bloom: "bg-bloom-500",
  sun: "bg-sun-500",
  sky: "bg-sky-500",
  mint: "bg-mint-500",
  violet: "bg-violet-500",
};

export function Panel({
  tone,
  seed,
  description,
  children,
}: {
  tone: PanelTone;
  seed: number;
  description: string;
  children: ReactNode;
}) {
  return (
    <div
      role="img"
      aria-label={description}
      className={`relative aspect-5/4 overflow-hidden sm:aspect-5/3 ${tones[tone]}`}
    >
      <Checker seed={seed} />
      <div
        aria-hidden="true"
        className="absolute inset-x-0 top-0 mx-auto w-[min(86%,26rem)] rounded-b-3xl bg-notch px-4 pt-3 pb-4 text-notch-ink"
      >
        <span className="mx-auto mb-3 block h-1.5 w-16 rounded-full bg-notch-raised" />
        {children}
      </div>
    </div>
  );
}
