export function Pipes({ count, direction }: { count: number; direction: "in" | "out" }) {
  const heights = Array.from({ length: count }, (_, row) => ((row + 0.5) / count) * 100);

  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 100 100"
      preserveAspectRatio="none"
      className="hidden size-full text-line-strong lg:block"
    >
      {heights.map((height) => (
        <path
          key={height}
          d={direction === "in" ? `M0 ${height} H50 V50 H100` : `M0 50 H50 V${height} H100`}
          fill="none"
          stroke="currentColor"
          strokeWidth={1}
          strokeDasharray="6 6"
          vectorEffect="non-scaling-stroke"
          className="animate-flow"
        />
      ))}
    </svg>
  );
}
