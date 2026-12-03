import type { SpriteArt } from "@/components/ui/sprite";

const rows = [
  "......LL......",
  ".....LLLL.....",
  "MMMMMMMMMMMMMM",
  "MMMMMMMMMMMMMM",
  "MM..........MM",
  "MM..........MM",
  "MM..........MM",
  "MM..........MM",
  "MM..........MM",
  "MM..........MM",
  "MM..........MM",
  "MM..........MM",
];

const frame = { M: "var(--color-sky-500)" };

const lit: SpriteArt = { rows, palette: { ...frame, L: "var(--color-sun-300)" } };

const dark: SpriteArt = { rows, palette: { ...frame, L: "var(--color-steel-500)" } };

export const gate = [lit, dark] as const;
