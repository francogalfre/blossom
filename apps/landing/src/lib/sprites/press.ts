import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  M: "var(--color-bloom-500)",
  Y: "var(--color-sun-300)",
  P: "var(--color-steel-400)",
  D: "light-dark(var(--color-steel-700), var(--color-cream-50))",
};

const head = ["MMMMMMMMMMMMMM", "MMMMMMMMMMMMMM", "MMYYMMMMMMYYMM", "MMMMMMMMMMMMMM"];

const rod = "MM...PPPP...MM";
const plate = "MM..DDDDDD..MM";
const gap = "MM..........MM";

const raised: SpriteArt = {
  palette,
  rows: [...head, rod, plate, gap, gap, gap, gap, gap, gap],
};

const lowered: SpriteArt = {
  palette,
  rows: [...head, rod, rod, rod, rod, rod, plate, gap, gap],
};

export const press = [raised, lowered] as const;
