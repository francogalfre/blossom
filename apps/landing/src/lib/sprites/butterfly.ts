import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  P: "var(--color-bloom-500)",
  L: "var(--color-sun-300)",
  K: "var(--color-bloom-800)",
};

const spread: SpriteArt = {
  palette,
  rows: [
    "PP...K...PP",
    "PLP..K..PLP",
    "PPPP.K.PPPP",
    ".PPPPKPPPP.",
    "..PPPKPPP..",
    ".PLP.K.PLP.",
    ".PP.....PP.",
  ],
};

const folded: SpriteArt = {
  palette,
  rows: [
    "...P.K.P...",
    "..PLPKPLP..",
    "..PPPKPPP..",
    "...PPKPP...",
    "...PPKPP...",
    "...PLKLP...",
    "....P.P....",
  ],
};

export const butterfly = [spread, folded] as const;
