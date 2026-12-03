import type { ReactNode } from "react";

export function NotchFooter({ children }: { children: ReactNode }) {
  return (
    <div className="flex h-12 items-center justify-between gap-3 border-t border-notch-line px-5 whitespace-nowrap text-eyebrow text-notch-ink-muted">
      {children}
    </div>
  );
}
