export type TileTone = "violet" | "sky" | "mint" | "bloom";

const tones: Record<TileTone, string> = {
  violet: "bg-violet-500",
  sky: "bg-sky-500",
  mint: "bg-mint-700",
  bloom: "bg-bloom-600",
};

export function Tile({ initials, tone }: { initials: string; tone: TileTone }) {
  return (
    <span
      className={`grid size-6 shrink-0 place-content-center rounded-md font-mono text-eyebrow-small font-medium text-white ${tones[tone]}`}
    >
      {initials}
    </span>
  );
}
