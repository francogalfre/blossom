import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  G: "var(--color-mint-500)",
  W: "var(--color-white)",
  Y: "var(--color-sun-500)",
};

const calm: SpriteArt = {
  palette,
  rows: [
    "............",
    "...GGGGGG...",
    "..GGGGGGGG..",
    ".GGGGGGGGGG.",
    ".GGGGGGGWGG.",
    ".GGGGGGWWGG.",
    ".GGWGGWWGGG.",
    ".GGWWWWGGGG.",
    ".GGGWWGGGGG.",
    "..GGGGGGGG..",
    "...GGGGGG...",
    "............",
  ],
};

const sparkled: SpriteArt = {
  palette,
  rows: [
    "Y..........Y",
    "...GGGGGG...",
    "..GGGGGGGG..",
    ".GGGGGGGGGG.",
    ".GGGGGGGWGG.",
    ".GGGGGGWWGG.",
    ".GGWGGWWGGG.",
    ".GGWWWWGGGG.",
    ".GGGWWGGGGG.",
    "..GGGGGGGG..",
    "...GGGGGG...",
    "Y..........Y",
  ],
};

export const tick = [calm, sparkled] as const;
