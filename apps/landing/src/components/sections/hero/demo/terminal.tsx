import type { DemoState } from "./state";

const words = { working: "working", needs: "needs you", done: "done", failed: "failed" };

const colors = {
  working: "text-ink-tertiary",
  needs: "text-accent",
  done: "text-added",
  failed: "text-removed",
};

const tabs = ["Problems", "Output", "Terminal"];

export function Terminal({ state }: { state: DemoState }) {
  return (
    <div className="flex h-36 shrink-0 flex-col border-t border-line-subtle">
      <div className="flex shrink-0 items-center gap-4 px-3.5 pt-2 pb-1 text-product-small tracking-wide uppercase">
        {tabs.map((tab) => (
          <span
            key={tab}
            className={
              tab === "Terminal"
                ? "border-b border-ink pb-0.5 text-ink"
                : "pb-0.5 text-ink-tertiary max-sm:hidden"
            }
          >
            {tab}
          </span>
        ))}
        <span className="ml-auto pb-0.5 normal-case text-ink-tertiary">zsh</span>
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-1 overflow-hidden px-3.5 py-1.5 font-mono text-product-small">
        <p className="text-ink">
          <span className="text-ink-tertiary">~/blossom $ </span>
          blossom status
        </p>
        {state.sessions.length === 0 ? <p className="text-ink-tertiary">no sessions yet</p> : null}
        {state.sessions.map((session) => (
          <p
            key={session.story.agent}
            className="grid grid-cols-[4.75rem_4.75rem_minmax(0,1fr)] gap-1"
          >
            <span className="text-ink-secondary">{session.story.agent}</span>
            <span className={colors[session.status]}>{words[session.status]}</span>
            <span className="truncate text-ink">{session.output.at(-1) ?? "starting"}</span>
          </p>
        ))}
      </div>
    </div>
  );
}
