import type { ReactNode } from "react";

const variants = {
  primary: "bg-surface-invert text-surface hover:opacity-85",
  secondary: "bg-surface-secondary text-ink hover:bg-line",
};

export function ButtonLink({
  href,
  variant,
  leading,
  children,
}: {
  href: string;
  variant: keyof typeof variants;
  leading?: ReactNode;
  children: ReactNode;
}) {
  return (
    <a
      href={href}
      className={`inline-flex h-10 items-center gap-2 rounded-full px-5 text-button-small transition duration-200 ease-out hover:-translate-y-px active:translate-y-0 active:scale-97 ${variants[variant]}`}
    >
      {leading}
      {children}
    </a>
  );
}
