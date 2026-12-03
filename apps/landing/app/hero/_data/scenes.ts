export type Tone = "light" | "medium" | "strong" | "deep";

export type Block = {
  identifier: string;
  side: "left" | "right";
  shape: "square" | "diamond" | "half";
};

export type Placement = {
  column: number;
  row: number;
  tone: Tone;
};

export type Scene = {
  clawTravel: number;
  riderRow: number;
  placements: Readonly<Record<string, Placement>>;
};

export const blocks: readonly Block[] = [
  { identifier: "base", side: "left", shape: "square" },
  { identifier: "stack", side: "left", shape: "square" },
  { identifier: "gem", side: "left", shape: "diamond" },
  { identifier: "step", side: "left", shape: "half" },
  { identifier: "anchor", side: "right", shape: "square" },
  { identifier: "crate", side: "right", shape: "square" },
  { identifier: "kite", side: "right", shape: "diamond" },
  { identifier: "spark", side: "right", shape: "diamond" },
  { identifier: "slab", side: "right", shape: "square" },
];

export const scenes: readonly Scene[] = [
  {
    clawTravel: 76,
    riderRow: 1,
    placements: {
      base: { column: 0, row: 0, tone: "strong" },
      step: { column: 1, row: 0, tone: "light" },
      anchor: { column: 0, row: 0, tone: "strong" },
      kite: { column: 0, row: 1, tone: "strong" },
    },
  },
  {
    clawTravel: 3,
    riderRow: 2,
    placements: {
      base: { column: 0, row: 0, tone: "strong" },
      stack: { column: 0, row: 1, tone: "light" },
      step: { column: 1, row: 0, tone: "light" },
      anchor: { column: 0, row: 0, tone: "medium" },
      crate: { column: 0, row: 1, tone: "light" },
      kite: { column: 0, row: 2, tone: "strong" },
      spark: { column: 1, row: 0, tone: "strong" },
    },
  },
  {
    clawTravel: 30,
    riderRow: 2,
    placements: {
      base: { column: 0, row: 0, tone: "medium" },
      stack: { column: 0, row: 1, tone: "light" },
      gem: { column: 1, row: 0, tone: "strong" },
      step: { column: 2, row: 0, tone: "light" },
      anchor: { column: 0, row: 0, tone: "strong" },
      kite: { column: 0, row: 1, tone: "strong" },
    },
  },
  {
    clawTravel: 88,
    riderRow: 1,
    placements: {
      base: { column: 0, row: 0, tone: "strong" },
      gem: { column: 1, row: 0, tone: "deep" },
      step: { column: 2, row: 0, tone: "medium" },
      anchor: { column: 0, row: 0, tone: "light" },
      slab: { column: 1, row: 0, tone: "strong" },
      kite: { column: 0, row: 1, tone: "strong" },
    },
  },
];

export function lastPlacement(identifier: string, sceneIndex: number): Placement | undefined {
  for (let distance = 0; distance < scenes.length; distance += 1) {
    const index = (sceneIndex - distance + scenes.length) % scenes.length;
    const placement = scenes[index]?.placements[identifier];
    if (placement !== undefined) {
      return placement;
    }
  }
  return undefined;
}
