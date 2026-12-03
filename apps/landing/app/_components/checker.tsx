const columns = 15;
const rows = 9;
const opacities = [0, 0, 0.08, 0.16, 0.28];

function opacityOf(column: number, row: number, seed: number): number {
  const hash = ((column + 1) * 73856093) ^ ((row + 1) * 19349663) ^ ((seed + 1) * 83492791);
  return opacities[Math.abs(hash) % opacities.length] ?? 0;
}

export function Checker({ seed }: { seed: number }) {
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
        const opacity = opacityOf(column, row, seed);
        return opacity === 0 ? null : (
          <rect
            key={cell}
            x={column}
            y={row}
            width={1}
            height={1}
            fill="var(--color-white)"
            fillOpacity={opacity}
          />
        );
      })}
    </svg>
  );
}
