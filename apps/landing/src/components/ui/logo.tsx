import catalog from "../../../../macos/resources/logos/catalog.json";

export type LogoName = keyof typeof catalog;

export type TileColors = {
  background: string;
  foreground: string;
};

export function Logo({
  name,
  colors,
  className,
}: {
  name: LogoName;
  colors: TileColors;
  className?: string;
}) {
  return (
    <span
      aria-hidden="true"
      className={`grid shrink-0 place-items-center ${className ?? ""}`}
      style={{ backgroundColor: colors.background, color: colors.foreground }}
    >
      <svg viewBox="0 0 24 24" fill="currentColor" className="size-3/5">
        <path d={catalog[name]} />
      </svg>
    </span>
  );
}
