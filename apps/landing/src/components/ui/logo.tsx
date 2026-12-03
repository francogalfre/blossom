import Image from "next/image";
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

const maximumInitialCount = 2;

function initialsOf(name: string): string {
  return name
    .split(/\s+/)
    .filter((word) => word.length > 0)
    .slice(0, maximumInitialCount)
    .map((word) => word.charAt(0).toUpperCase())
    .join("");
}

type LogoProps = {
  name: string;
  logo: LogoName | undefined;
  colors: TileColors;
  picture?: string | undefined;
  className?: string;
};

export function Logo({ name, logo, colors, picture, className }: LogoProps) {
  const gradientIdentifier = useId();
  const hasGradient = colors.gradient !== undefined;

  return (
    <span
      aria-hidden="true"
      className={`grid shrink-0 place-items-center ring-1 ring-black/10 ring-inset ${className ?? ""}`}
      style={{ backgroundColor: colors.background, color: colors.foreground }}
    >
      {picture !== undefined ? (
        <Image
          src={`/logos/${picture}.svg`}
          alt=""
          width={24}
          height={24}
          unoptimized
          className="size-3/5"
        />
      ) : logo === undefined ? (
        <svg viewBox="0 0 24 24" fill="currentColor" className="size-full font-semibold">
          <text x="12" y="12" fontSize="10" textAnchor="middle" dominantBaseline="central">
            {initialsOf(name)}
          </text>
        </svg>
      ) : (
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
          <use href={`#${logoSymbol(logo)}`} />
        </svg>
      )}
    </span>
  );
}
