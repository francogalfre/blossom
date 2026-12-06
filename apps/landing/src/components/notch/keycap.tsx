import type { ReactNode } from "react";

export function Keycap({ children }: { children: ReactNode }) {
  return (
    <kbd className="inline-grid min-w-4.5 place-items-center rounded-key border border-current/25 px-1 font-sans text-product-small leading-4 opacity-80">
      {children}
    </kbd>
  );
}
