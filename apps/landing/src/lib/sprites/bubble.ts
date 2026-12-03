import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  B: "var(--color-bloom-600)",
  W: "var(--color-white)",
  P: "var(--color-bloom-500)",
};

const raised: SpriteArt = {
  palette,
  rows: [
    ".BBBBBBBBBB.",
    "BWWWWWWWWWWB",
    "BWWWWPPWWWWB",
    "BWWWPWWPWWWB",
    "BWWWWWWPWWWB",
    "BWWWWWPWWWWB",
    "BWWWWWWWWWWB",
    "BWWWWWPWWWWB",
    "BWWWWWWWWWWB",
    ".BBBBBBBBBB.",
    "..BBB.......",
    "..B.........",
  ],
};

const dropped: SpriteArt = {
  palette,
  rows: [
    ".BBBBBBBBBB.",
    "BWWWWWWWWWWB",
    "BWWWWWWWWWWB",
    "BWWWWPPWWWWB",
    "BWWWPWWPWWWB",
    "BWWWWWWPWWWB",
    "BWWWWWPWWWWB",
    "BWWWWWWWWWWB",
    "BWWWWWPWWWWB",
    ".BBBBBBBBBB.",
    "..BBB.......",
    "..B.........",
  ],
};

export const bubble = [raised, dropped] as const;
