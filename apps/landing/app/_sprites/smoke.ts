import type { SpriteArt } from "../_components/sprite";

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
