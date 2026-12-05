import Link from "next/link";
import type { ReactNode } from "react";

const variants = {
  primary:
    "rounded-full border border-ink bg-ink text-surface hover:border-ink-hover hover:bg-ink-hover active:bg-ink",
  download: "download-action rounded-full",
  secondary:
    "rounded-full border border-line-subtle bg-card-raised text-ink hover:bg-card-deep active:bg-card-raised",
  tertiary: "bg-transparent p-0 text-accent hover:text-accent-hover",
};

const sizes = {
  default: "px-[1.45em] py-[0.89em] text-body leading-none",
  small: "h-8 px-[1.15em] text-caption font-medium leading-none",
  plain: "text-body leading-normal",
};

type ButtonLinkProps = {
  href: string;
  variant: keyof typeof variants;
  size?: keyof typeof sizes;
  external?: boolean;
  className?: string;
  children: ReactNode;
};

export function ButtonLink({
  href,
  variant,
  size,
  external = false,
  className = "",
  children,
}: ButtonLinkProps) {
  const resolvedSize = size ?? (variant === "tertiary" ? "plain" : "default");
  const classes = `inline-flex items-center justify-center gap-1.5 ${variants[variant]} ${sizes[resolvedSize]} ${className}`;

  if (external || href.startsWith("http") || href.startsWith("#")) {
    return (
      <a
        href={href}
        target={external ? "_blank" : undefined}
        rel={external ? "noopener noreferrer" : undefined}
        className={classes}
      >
        {children}
      </a>
    );
  }

  return (
    <Link href={href} className={classes}>
      {children}
    </Link>
  );
}
