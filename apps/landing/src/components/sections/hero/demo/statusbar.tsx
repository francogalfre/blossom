import { Bell, CircleX, GitBranch, RefreshCw, TriangleAlert } from "lucide-react";
import type { DemoState } from "./state";

export function StatusBar({ state }: { state: DemoState }) {
  const sessions = state.sessions.length;
  const requests = state.sessions.filter((session) => session.request !== undefined).length;
  return (
    <div className="flex h-7 shrink-0 items-center gap-3.5 border-t border-line-subtle bg-card px-3.5 text-product-small text-ink-secondary">
      <span className="flex items-center gap-1">
        <GitBranch aria-hidden="true" className="size-3" />
        feat/notch
      </span>
      <span className="flex items-center gap-1 max-sm:hidden">
        <RefreshCw aria-hidden="true" className="size-3" />
        0↓ 2↑
      </span>
      <span className="flex items-center gap-1 max-sm:hidden">
        <CircleX aria-hidden="true" className="size-3" />0
        <TriangleAlert aria-hidden="true" className="size-3" />0
      </span>
      <span>
        {sessions} {sessions === 1 ? "session" : "sessions"}
      </span>
      <span className={requests > 0 ? "text-accent" : ""}>
        {requests} {requests === 1 ? "request" : "requests"}
      </span>
      <span aria-hidden="true" className="ml-auto flex items-center gap-3.5 max-md:hidden">
        <span>Ln 42, Col 5</span>
        <span>Spaces: 4</span>
        <span>UTF-8</span>
        <span>Rust</span>
        <Bell className="size-3" />
      </span>
    </div>
  );
}
