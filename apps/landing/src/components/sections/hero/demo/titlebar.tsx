import { ArrowLeft, ArrowRight, ArrowUpRight, PanelLeft, Plus, Settings } from "lucide-react";
import type { ReactNode } from "react";
import type { DemoAction, DemoState } from "./state";
import { stories } from "./story";

type TitleBarProps = {
  lights: ReactNode;
  state: DemoState;
  dispatch: (action: DemoAction) => void;
};

export function TitleBar({ lights, state, dispatch }: TitleBarProps) {
  const waiting = stories.filter(
    (story) => !state.sessions.some((session) => session.story.agent === story.agent),
  );

  function runAll() {
    for (const story of waiting) {
      dispatch({ type: "launch", agent: story.agent });
    }
  }

  return (
    <div className="relative flex h-11 shrink-0 items-center gap-3 border-b border-line-subtle px-3.5 text-ink-tertiary">
      <span className="relative z-1">{lights}</span>
      <span aria-hidden="true" className="ml-3 flex items-center gap-3 max-sm:hidden">
        <PanelLeft className="size-4" />
        <ArrowLeft className="size-4" />
        <ArrowRight className="size-4 opacity-50" />
      </span>
      <span className="pointer-events-none absolute inset-x-0 text-center text-product-large text-ink-secondary max-sm:hidden">
        blossom
      </span>
      <span className="ml-auto flex items-center gap-3">
        <span aria-hidden="true" className="flex items-center gap-3 max-md:hidden">
          <Plus className="size-4" />
          <Settings className="size-4" />
        </span>
        <button
          type="button"
          onClick={runAll}
          disabled={waiting.length === 0}
          className="relative flex items-center gap-1 rounded-full bg-accent px-3 py-1 text-product font-medium text-white transition-colors enabled:hover:bg-accent-hover disabled:opacity-50"
        >
          Run every agent
          <ArrowUpRight aria-hidden="true" className="size-3.5" />
        </button>
      </span>
    </div>
  );
}
