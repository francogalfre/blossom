import type { ReactNode } from "react";

type NotchFooterProps = {
  children: ReactNode;
};

export function NotchFooter({ children }: NotchFooterProps) {
  return (
    <div className="flex h-12 items-center justify-between gap-3 border-t border-notch-line px-4 whitespace-nowrap sm:px-5 text-eyebrow text-notch-ink-muted">
      {children}
    </div>
  );
}
