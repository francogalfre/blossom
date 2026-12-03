const patterns = {
  fine: {
    columns: 15,
    rows: 9,
    fill: "var(--color-white)",
    opacities: [0, 0, 0.08, 0.16, 0.28],
  },
  blocks: {
    columns: 8,
    rows: 5,
    fill: "var(--color-bloom-300)",
    opacities: [0, 0.15, 0.3, 0.45, 0.65],
  },
};

export type Pattern = keyof typeof patterns;

function opacityOf(
  opacities: readonly number[],
  column: number,
  row: number,
  seed: number,
): number {
  const hash = ((column + 1) * 73856093) ^ ((row + 1) * 19349663) ^ ((seed + 1) * 83492791);
  return opacities[Math.abs(hash) % opacities.length] ?? 0;
}

type CheckerProps = {
  seed: number;
  pattern: Pattern;
};

export function Checker({ seed, pattern }: CheckerProps) {
  const { columns, rows, fill, opacities } = patterns[pattern];

  return (
    <svg
      aria-hidden="true"
      viewBox={`0 0 ${columns} ${rows}`}
      preserveAspectRatio="xMidYMid slice"
      shapeRendering="crispEdges"
      className="absolute inset-0 size-full"
    >
      {Array.from({ length: columns * rows }, (_, cell) => {
        const column = cell % columns;
        const row = Math.floor(cell / columns);
        const opacity = opacityOf(opacities, column, row, seed);

        if (opacity === 0) {
          return null;
        }

        return (
          <rect
            key={cell}
            x={column}
            y={row}
            width={1}
            height={1}
            fill={fill}
            fillOpacity={opacity}
          />
        );
      })}
    </svg>
  );
}
