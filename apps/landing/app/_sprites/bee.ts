import type { SpriteArt } from "../_components/sprite";

const palette = {
  W: "var(--color-white)",
  Y: "var(--color-sun-300)",
  K: "var(--color-steel-950)",
};

const lifted: SpriteArt = {
  palette,
  rows: [
    "....WW.WW...",
    "...WWWWWW...",
    "..YKYYKYKK..",
    "KYYKYYKYKWK.",
    ".YYKYYKYKKK.",
    "..YKYYKYKK..",
  ],
};

const lowered: SpriteArt = {
  palette,
  rows: [
    "............",
    "..WWWWWWWW..",
    "..YKYYKYKK..",
    "KYYKYYKYKWK.",
    ".YYKYYKYKKK.",
    "..YKYYKYKK..",
  ],
};

export const bee = [lifted, lowered] as const;
