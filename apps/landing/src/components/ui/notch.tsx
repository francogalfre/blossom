import type { ReactNode } from "react";

type NotchProps = {
  children: ReactNode;
  className?: string;
};

export function Notch({ children, className }: NotchProps) {
  return (
    <div
      className={`mx-auto w-full max-w-90 rounded-b-2xl bg-notch text-body-small text-notch-ink ${className ?? ""}`}
    >
      {children}
    </div>
  );
}
