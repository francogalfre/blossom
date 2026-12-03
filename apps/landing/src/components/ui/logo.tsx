import { useId } from "react";
import catalog from "../../../../macos/resources/logos/catalog.json";

export type LogoName = keyof typeof catalog;

export type TileColors = {
  background: string;
  foreground: string;
  gradient?: string;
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
  const gradientIdentifier = useId();

  return (
    <span
      aria-hidden="true"
      className={`grid shrink-0 place-items-center ${className ?? ""}`}
      style={{ backgroundColor: colors.background, color: colors.foreground }}
    >
      <svg
        viewBox="0 0 24 24"
        fill={colors.gradient === undefined ? "currentColor" : `url(#${gradientIdentifier})`}
        className="size-3/5"
      >
        {colors.gradient === undefined ? null : (
          <linearGradient
            id={gradientIdentifier}
            x1="0"
            y1="24"
            x2="24"
            y2="0"
            gradientUnits="userSpaceOnUse"
          >
            <stop offset="0.5" stopColor={colors.foreground} />
            <stop offset="0.72" stopColor={colors.gradient} />
          </linearGradient>
        )}
        <path d={catalog[name]} />
      </svg>
    </span>
  );
}
