import type { SpriteArt } from "@/components/ui/sprite";

const palette = { X: "var(--color-steel-500)" };

const upright: SpriteArt = {
  palette,
  rows: [
    "....X....",
    ".X.XXX.X.",
    "..XXXXX..",
    ".XXX.XXX.",
    "XXX...XXX",
    ".XXX.XXX.",
    "..XXXXX..",
    ".X.XXX.X.",
    "....X....",
  ],
};

const turned: SpriteArt = {
  palette,
  rows: [
    "..X...X..",
    "..XXXXX..",
    "XXXXXXXXX",
    ".XXX.XXX.",
    ".XX...XX.",
    ".XXX.XXX.",
    "XXXXXXXXX",
    "..XXXXX..",
    "..X...X..",
  ],
};

export const gear = [upright, turned] as const;
