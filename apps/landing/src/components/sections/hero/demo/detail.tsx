import { Check } from "lucide-react";
import type { DemoAction, DemoState, Session } from "./state";
import { elapsed } from "./state";
import { Keycap } from "@/components/notch/keycap";
import { Tile } from "@/components/notch/tile";
import { adapterNamed } from "@/lib/data/adapters";

type DetailProps = {
  state: DemoState;
  session: Session;
  dispatch: (action: DemoAction) => void;
};

const statusNames = { working: "Working", needs: "Needs you", done: "Done", failed: "Failed" };

export function Detail({ state, session, dispatch }: DetailProps) {
  const isWorking = session.status === "working";
  return (
    <div className="flex flex-col gap-3 px-4 pb-3">
      <div className="flex items-center gap-2.5">
        <Tile agent={session.story.agent} className="size-8 rounded-panel" />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="truncate text-product-large font-semibold text-white">
            {session.story.title}
          </span>
          <span className="text-product-small text-white/55">
            {adapterNamed(session.story.agent).name} · {statusNames[session.status]}
          </span>
        </span>
        <span className="text-product-small tabular-nums text-white/55">
          {elapsed(state.clock - session.startedAt)}
        </span>
      </div>
      <div className="flex flex-wrap gap-1">
        {[session.story.repository, session.story.branch, session.story.file].map((label) => (
          <span
            key={label}
            className="rounded-tile border border-notch-line px-1.5 py-px font-mono text-product-small text-white/70"
          >
            {label}
          </span>
        ))}
      </div>
      <ul className="flex flex-col gap-1">
        {session.steps.map((step, index) => {
          const isCurrent = isWorking && index === session.steps.length - 1;
          return (
            <li key={step} className="flex items-center gap-2 text-product">
              {isCurrent ? (
                <span
                  aria-hidden="true"
                  className="size-3.5 animate-spin rounded-full border-2 border-white/20 border-t-white"
                />
              ) : (
                <Check aria-hidden="true" className="size-3.5 text-success" strokeWidth={2.5} />
              )}
              <span className={isCurrent ? "text-white" : "text-white/60"}>{step}</span>
            </li>
          );
        })}
      </ul>
      <div className="rounded-panel border border-notch-line bg-notch-raised px-3 py-2 font-mono text-product-small">
        {session.output.slice(-3).map((line, index, lines) => (
          <p
            key={`${index} ${line}`}
            className={`truncate ${index === lines.length - 1 ? "text-white" : "text-white/55"}`}
          >
            {line}
          </p>
        ))}
      </div>
      <div className="flex items-center justify-between text-product-small text-white/55">
        <button
          type="button"
          onClick={() => dispatch({ type: "open", panel: { kind: "peek" } })}
          className="hover:text-white"
        >
          ‹ All sessions
        </button>
        <span className="flex items-center gap-1.5">
          <Keycap>esc</Keycap> back
        </span>
      </div>
    </div>
  );
}
