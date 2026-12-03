import type { SpriteArt } from "@/components/ui/sprite";

export const factory: SpriteArt = {
  palette: {
    B: "var(--color-bloom-500)",
    C: "var(--color-bloom-700)",
    D: "var(--color-bloom-300)",
    Y: "var(--color-sun-300)",
    K: "var(--color-steel-950)",
  },
  rows: [
    "............CC....",
    "............CC....",
    "............YY....",
    "............CC....",
    "...B...B...BCC....",
    "..BB..BB..BBCC....",
    ".BBB.BBB.BBBCC....",
    "BBBBBBBBBBBBCCDDDD",
    "BBBBBBBBBBBBCCDDDD",
    "BYYBBYYBBYYBCCDKKD",
    "BYYBBYYBBYYBCCDKKD",
    "BBBBBBBBBBBBCCDDDD",
    "BBBBKKKBBBBBCCDDDD",
    "BBBBKKKBBBBBCCDDDD",
  ],
};
