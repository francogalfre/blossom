import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  x: "currentColor",
  o: "var(--color-bloom-400)",
};

export const screen: SpriteArt = {
  palette,
  rows: ["xxxxxxxxx", "x.......x", "x.......x", "x.......x", "xxxxxxxxx", "...xxx...", "..xxxxx.."],
};

export const sun: SpriteArt = {
  palette,
  rows: [
    "....x....",
    ".x.....x.",
    "...xxx...",
    "..xxxxx..",
    "x.xxxxx.x",
    "..xxxxx..",
    "...xxx...",
    ".x.....x.",
    "....x....",
  ],
};

export const moon: SpriteArt = {
  palette,
  rows: [
    "...xxxx..",
    "..xxx....",
    ".xxx.....",
    ".xxx.....",
    ".xxx.....",
    ".xxxx...x",
    "..xxxxxxx",
    "...xxxxx.",
  ],
};

export const check: SpriteArt = {
  palette,
  rows: ["........o", ".......o.", "o.....o..", ".o...o...", "..o.o....", "...o....."],
};

export const question: SpriteArt = {
  palette,
  rows: [
    ".xxxxxxx.",
    "x.......x",
    "x..ooo..x",
    "x....o..x",
    "x...o...x",
    "x.......x",
    "x...o...x",
    ".xxxxxxx.",
    "..x......",
  ],
};
