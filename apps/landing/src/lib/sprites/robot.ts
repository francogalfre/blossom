import type { SpriteArt } from "@/components/ui/sprite";

const rows = [
  "......AA......",
  "......SS......",
  "...BBBBBBBB...",
  "..BBBBBBBBBB..",
  "..BBKKBBKKBB..",
  "..BBKKBBKKBB..",
  "..BBBBBBBBBB..",
  "..BBBPPPPBBB..",
  "...BBBBBBBB...",
  "....SSSSSS....",
  "..CCCCCCCCCC..",
  ".BCCCCPPCCCCB.",
  ".BCCCCCCCCCCB.",
  "..CCCCCCCCCC..",
  "...SS....SS...",
  "..SSS....SSS..",
];

const body = {
  B: "light-dark(var(--color-steel-900), var(--color-cream-50))",
  C: "light-dark(var(--color-steel-700), var(--color-cream-200))",
  K: "light-dark(var(--color-cream-50), var(--color-steel-950))",
  S: "var(--color-steel-400)",
  P: "var(--color-bloom-500)",
};

const idle: SpriteArt = { rows, palette: { ...body, A: "var(--color-bloom-400)" } };

const signaling: SpriteArt = { rows, palette: { ...body, A: "var(--color-sun-300)" } };

export const robot = [idle, signaling] as const;
