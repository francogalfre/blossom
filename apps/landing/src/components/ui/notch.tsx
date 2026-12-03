import type { ReactNode } from "react";

export function Notch({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <div
      className={`mx-auto w-full max-w-90 rounded-b-2xl bg-notch text-body-small text-notch-ink ${className ?? ""}`}
    >
      {children}
    </div>
  );
}
