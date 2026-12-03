import { useId } from "react";
import type catalog from "../../../../macos/resources/logos/catalog.json";

export type LogoName = keyof typeof catalog;

export function logoSymbol(name: LogoName): string {
  return `logo-${name}`;
}

export type TileColors = {
  background: string;
  foreground: string;
  gradient?: string;
};

type LogoProps = {
  name: LogoName;
  colors: TileColors;
  className?: string;
};

export function Logo({ name, colors, className }: LogoProps) {
  const gradientIdentifier = useId();
  const hasGradient = colors.gradient !== undefined;

  return (
    <span
      aria-hidden="true"
      className={`grid shrink-0 place-items-center ring-1 ring-black/10 ring-inset ${className ?? ""}`}
      style={{ backgroundColor: colors.background, color: colors.foreground }}
    >
      <svg
        viewBox="0 0 24 24"
        fill={hasGradient ? `url(#${gradientIdentifier})` : "currentColor"}
        className="size-3/5"
      >
        {hasGradient ? (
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
        ) : null}
        <use href={`#${logoSymbol(name)}`} />
      </svg>
    </span>
  );
}
