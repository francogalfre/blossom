import type { ReactNode } from "react";
import { chevron } from "@/lib/sprites/icons";
import { Sprite } from "@/components/ui/sprite";

export function Action({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a
      href={href}
      className="group/action inline-flex h-10 self-start items-center gap-3 rounded-md bg-action px-4 text-button-small text-ink transition-colors hover:bg-action-strong"
    >
      {children}
      <Sprite
        art={chevron}
        className="w-1.5 transition-transform duration-300 group-hover/action:translate-x-1"
      />
    </a>
  );
}
