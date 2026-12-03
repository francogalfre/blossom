import type { ReactNode } from "react";

export function Keycap({ children }: { children: ReactNode }) {
  return (
    <kbd className="rounded-sm border border-notch-line px-1.5 font-mono text-eyebrow-small text-notch-ink-muted">
      {children}
    </kbd>
  );
}
