import type { SpriteArt } from "@/components/ui/sprite";

export const pot: SpriteArt = {
  palette: {
    P: "var(--color-bloom-300)",
    Y: "var(--color-sun-300)",
    G: "var(--color-mint-500)",
    T: "var(--color-bloom-600)",
    D: "var(--color-bloom-800)",
  },
  rows: [
    "....PP......",
    "...PYYP.....",
    "....PP..PP..",
    ".....G.PYYP.",
    "..PP.G..PP..",
    ".PYYPG..G...",
    "..PP.GG.G...",
    "...G..GGG...",
    "...GG..G....",
    ".TTTTTTTTTT.",
    ".TTTTTTTTTT.",
    "..TDDDDDDT..",
    "..TTTTTTTT..",
    "...TTTTTT...",
  ],
};
