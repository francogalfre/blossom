import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  P: "var(--color-bloom-400)",
  L: "var(--color-bloom-200)",
  G: "var(--color-mint-500)",
};

export const tulip: SpriteArt = {
  palette,
  rows: [
    "P..P..P",
    "PP.P.PP",
    "PPPPPPP",
    "PLPPPPP",
    ".PPPPP.",
    "...G...",
    "...G...",
    "GG.G...",
    ".GGG.GG",
    "...GGG.",
    "...G...",
  ],
};
