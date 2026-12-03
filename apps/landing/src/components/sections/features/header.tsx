import type { ReactNode } from "react";
import { AgentIcon } from "@/components/ui/agent";

function Agents() {
  return (
    <span className="flex items-center gap-2">
      <span className="flex -space-x-1.5">
        <AgentIcon identifier="claude" className="size-5 rounded-md" />
        <AgentIcon identifier="codex" className="size-5 rounded-md" />
      </span>
      <span aria-hidden="true" className="size-1.5 rounded-full bg-sun-500" />
    </span>
  );
}

export function NotchHeader({ label, trailing }: { label: string; trailing?: ReactNode }) {
  return (
    <div className="flex h-10 items-center justify-between px-5 text-eyebrow text-notch-ink-muted">
      <span>{label}</span>
      {trailing ?? <Agents />}
    </div>
  );
}
