import type { SpriteArt } from "@/components/ui/sprite";

const rows = ["a.a.a", ".bbb.", "cc.cc", ".ddd.", "e.e.e"];

export const mark: SpriteArt = {
  rows,
  palette: {
    a: "var(--color-bloom-200)",
    b: "var(--color-bloom-300)",
    c: "var(--color-bloom-400)",
    d: "var(--color-bloom-500)",
    e: "var(--color-bloom-600)",
  },
};

export const silhouette: SpriteArt = {
  rows,
  palette: {
    a: "currentColor",
    b: "currentColor",
    c: "currentColor",
    d: "currentColor",
    e: "currentColor",
  },
};
