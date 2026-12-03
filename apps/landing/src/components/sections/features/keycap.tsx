import type { ReactNode } from "react";

type KeycapProps = {
  children: ReactNode;
};

export function Keycap({ children }: KeycapProps) {
  return (
    <kbd className="rounded-sm border border-notch-line px-1.5 font-mono text-eyebrow-small text-notch-ink-muted">
      {children}
    </kbd>
  );
}
