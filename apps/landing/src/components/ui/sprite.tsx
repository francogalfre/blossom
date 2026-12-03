export type SpriteArt = {
  rows: readonly string[];
  palette: Readonly<Record<string, string>>;
};

type Run = {
  column: number;
  row: number;
  width: number;
  fill: string;
};

function runsOf(art: SpriteArt): Run[] {
  return art.rows.flatMap((symbols, row) => {
    const runs: Run[] = [];
    let column = 0;

    while (column < symbols.length) {
      const symbol = symbols.charAt(column);
      let end = column + 1;

      while (end < symbols.length && symbols.charAt(end) === symbol) {
        end += 1;
      }

      const fill = art.palette[symbol];

      if (fill !== undefined) {
        runs.push({ column, row, width: end - column, fill });
      }

      column = end;
    }

    return runs;
  });
}

type SpriteProps = {
  art: SpriteArt;
  className?: string;
};

export function Sprite({ art, className }: SpriteProps) {
  const width = art.rows[0]?.length ?? 0;
  const height = art.rows.length;

  return (
    <svg
      viewBox={`0 0 ${width} ${height}`}
      shapeRendering="crispEdges"
      aria-hidden="true"
      className={className}
    >
      {runsOf(art).map((run) => (
        <rect
          key={`${run.column}-${run.row}`}
          x={run.column}
          y={run.row}
          width={run.width}
          height={1}
          fill={run.fill}
        />
      ))}
    </svg>
  );
}
