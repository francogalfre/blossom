import catalog from "../../../macos/resources/logos/catalog.json";

export type LogoName = keyof typeof catalog;

export type TileColors = {
  background: string;
  foreground: string;
};

const maximumInitialCount = 2;

function initialsOf(name: string): string {
  return name
    .split(/\s+/)
    .filter((word) => word.length > 0)
    .slice(0, maximumInitialCount)
    .map((word) => word.charAt(0).toUpperCase())
    .join("");
}

export function Logo({
  name,
  logo,
  colors,
  className,
}: {
  name: string;
  logo: LogoName | undefined;
  colors: TileColors;
  className?: string;
}) {
  return (
    <span
      aria-hidden="true"
      className={`grid shrink-0 place-items-center ${className ?? ""}`}
      style={{ backgroundColor: colors.background, color: colors.foreground }}
    >
      {logo === undefined ? (
        <svg viewBox="0 0 24 24" fill="currentColor" className="size-full font-semibold">
          <text x="12" y="12" fontSize="10" textAnchor="middle" dominantBaseline="central">
            {initialsOf(name)}
          </text>
        </svg>
      ) : (
        <svg viewBox="0 0 24 24" fill="currentColor" className="size-3/5">
          <path d={catalog[logo]} />
        </svg>
      )}
    </span>
  );
}
