import type { SpriteArt } from "@/components/ui/sprite";

const palette = {
  P: "var(--color-bloom-300)",
  L: "var(--color-bloom-100)",
  D: "var(--color-bloom-500)",
  Y: "var(--color-sun-300)",
  G: "var(--color-mint-500)",
};

const closed: SpriteArt = {
  palette,
  rows: [
    "......PPPP......",
    ".....PPPPPP.....",
    "..PP.PPLLPP.PP..",
    ".PPPPPDPPDPPPPP.",
    ".PPLPPDYYDPPLPP.",
    ".PPPPDYYYYDPPPP.",
    "..PPPDYYYYDPPP..",
    "...PPPDYYDPPP...",
    "..PPPPPDDPPPPP..",
    "..PPLPP.GPPLPP..",
    "...PPP..G.PPP...",
    "........G.......",
    ".....GG.G.......",
    "......GGG.GG....",
    "........GGG.....",
    "........G.......",
  ],
};

const open: SpriteArt = {
  palette,
  rows: [
    ".....PPPPPP.....",
    "....PPPPPPPP....",
    ".PPP.PPLLPP.PPP.",
    "PPPPPPDPPDPPPPPP",
    "PPPLPPDYYDPPLPPP",
    "PPPPPDYYYYDPPPPP",
    ".PPPPDYYYYDPPPP.",
    "..PPPPDYYDPPPP..",
    ".PPPPPPDDPPPPPP.",
    ".PPPLPP.GPPLPPP.",
    "..PPPP..G.PPPP..",
    "........G.......",
    "......G.G.......",
    "......GGG..GG...",
    "........GGGG....",
    "........G.......",
  ],
};

export const flower = [closed, open] as const;
