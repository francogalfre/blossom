import type { DemoAction, DemoState } from "./state";
import { elapsed } from "./state";
import { Chip } from "@/components/notch/chip";
import { StatusIcon } from "@/components/notch/icon";
import { Keycap } from "@/components/notch/keycap";
import { Tile } from "@/components/notch/tile";

type PeekProps = {
  state: DemoState;
  dispatch: (action: DemoAction) => void;
};

export function Peek({ state, dispatch }: PeekProps) {
  const hasFinished = state.sessions.some(
    (session) => session.status === "done" || session.status === "failed",
  );
  return (
    <div className="flex flex-col">
      <ul className="flex flex-col gap-0.5 px-2 pb-2">
        {state.sessions.map((session) => (
          <li key={session.story.agent}>
            <button
              type="button"
              onClick={() =>
                dispatch({ type: "open", panel: { kind: "detail", agent: session.story.agent } })
              }
              className="flex w-full items-center gap-2.5 rounded-panel px-2 py-1.5 text-left hover:bg-white/8 focus-visible:bg-white/8"
            >
              <Tile agent={session.story.agent} className="size-6 rounded-tile" />
              <span className="flex min-w-0 flex-1 flex-col">
                <span className="flex items-center gap-1.5">
                  <StatusIcon status={session.status} />
                  <span className="truncate text-product-large font-medium text-white">
                    {session.story.title}
                  </span>
                </span>
                <span className="truncate pl-5 text-product-small text-white/55">
                  {session.steps.at(-1) ?? "Starting"}
                </span>
              </span>
              {session.status === "working" ? (
                <span className="shrink-0 text-product-small tabular-nums text-white/55">
                  {elapsed(state.clock - session.startedAt)}
                </span>
              ) : (
                <Chip status={session.status} />
              )}
            </button>
          </li>
        ))}
      </ul>
      <div className="flex items-center justify-between gap-3 border-t border-notch-line px-4 py-2 text-product-small text-white/55">
        {hasFinished ? (
          <button
            type="button"
            onClick={() => dispatch({ type: "clear" })}
            className="hover:text-white"
          >
            Clear finished
          </button>
        ) : (
          <span>Click a row for its steps</span>
        )}
        <span className="flex items-center gap-1.5">
          <Keycap>esc</Keycap> close
        </span>
      </div>
    </div>
  );
}
