import type { SpriteArt } from "@/components/ui/sprite";

const palette = { S: "var(--color-steel-400)" };

const rising: SpriteArt = {
  palette,
  rows: ["..SS..", ".SSSS.", ".SSSS.", "..SS..", "......", "...S.."],
};

const drifting: SpriteArt = {
  palette,
  rows: ["...SS.", "..SSSS", "..SSSS", "...SS.", ".S....", "......"],
};

export const smoke = [rising, drifting] as const;
