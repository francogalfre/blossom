import type { ReactNode } from "react";

type CardProps = {
  identifier: string;
  title: string;
  description: string;
  backdrop: "bg-sand" | "bg-stone" | "bg-clay" | "bg-sage";
  action: ReactNode;
  className?: string;
  children: ReactNode;
};

export function Card({
  identifier,
  title,
  description,
  backdrop,
  action,
  className = "",
  children,
}: CardProps) {
  return (
    <article
      id={identifier}
      className={`flex scroll-mt-24 flex-col overflow-hidden rounded-card border border-line-subtle bg-card ${className}`}
    >
      <div className="flex flex-col gap-1.5 p-6 pb-0">
        <h3 className="text-lead text-ink">{title}</h3>
        <p className="max-w-[34rem] text-body text-ink-secondary text-pretty">{description}</p>
        <div className="pt-2">{action}</div>
      </div>
      <div
        className={`m-2 mt-6 flex min-h-[23rem] grow items-center justify-center rounded-panel p-5 sm:p-8 ${backdrop}`}
      >
        {children}
      </div>
    </article>
  );
}
