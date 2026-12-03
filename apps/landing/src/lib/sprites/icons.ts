import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  x: "currentColor",
  o: "var(--color-bloom-400)",
};

export const chevron: SpriteArt = {
  palette,
  rows: ["x..", ".x.", "..x", ".x.", "x.."],
};

export const arrow: SpriteArt = {
  palette,
  rows: ["....x..", ".....x.", "xxxxxxx", ".....x.", "....x.."],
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

export const terminal: SpriteArt = {
  palette,
  rows: [
    "xxxxxxxxxxx",
    "x.........x",
    "x.o.......x",
    "x..o......x",
    "x.o..ooo..x",
    "x.........x",
    "xxxxxxxxxxx",
  ],
};

export const check: SpriteArt = {
  palette,
  rows: ["........o", ".......o.", "o.....o..", ".o...o...", "..o.o....", "...o....."],
};

export const plug: SpriteArt = {
  palette,
  rows: [
    "..x...x..",
    "..x...x..",
    ".xxxxxxx.",
    ".xxxoxxx.",
    ".xxxxxxx.",
    "..xxxxx..",
    "...xxx...",
    "....x....",
    "....x....",
  ],
};

export const block: SpriteArt = {
  palette,
  rows: [
    "...ooo...",
    "...ooo...",
    "xxxxxxxxx",
    "xxxxxxxxx",
    "xxxxxxx..",
    "xxxxxxx..",
    "xxxxxxxxx",
    "xxxxxxxxx",
  ],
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

export const pointer: SpriteArt = {
  palette,
  rows: [
    "x......",
    "xx.....",
    "xxx....",
    "xxxx...",
    "xxxxx..",
    "xxxxxx.",
    "xxxx...",
    "x..xx..",
    "...xx..",
    "....x..",
  ],
};

export const lock: SpriteArt = {
  palette,
  rows: [
    "..xxxxx..",
    ".x.....x.",
    ".x.....x.",
    "xxxxxxxxx",
    "xxxxxxxxx",
    "xxxxoxxxx",
    "xxxxoxxxx",
    "xxxxxxxxx",
  ],
};
