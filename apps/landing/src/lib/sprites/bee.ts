import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  W: "var(--color-steel-300)",
  Y: "var(--color-sun-300)",
  K: "var(--color-steel-700)",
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
