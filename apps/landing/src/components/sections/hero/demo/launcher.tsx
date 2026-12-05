import { Play } from "lucide-react";
import type { DemoAction, DemoState } from "./state";
import { adapterNamed } from "@/lib/data/adapters";
import { stories } from "./story";
import { Tile } from "@/components/notch/tile";

type LauncherProps = {
  state: DemoState;
  dispatch: (action: DemoAction) => void;
};

const labels = { working: "Working", needs: "Needs you", done: "Done", failed: "Failed" };

const labelColors = {
  working: "text-ink-tertiary",
  needs: "text-accent",
  done: "text-added",
  failed: "text-removed",
};

export function Launcher({ state, dispatch }: LauncherProps) {
  return (
    <ul className="flex gap-1 overflow-x-auto md:flex-col md:overflow-visible">
      {stories.map((story) => {
        const session = state.sessions.find((candidate) => candidate.story.agent === story.agent);
        const isBusy = session?.status === "working" || session?.status === "needs";
        const name = adapterNamed(story.agent).name;
        return (
          <li key={story.agent} className="shrink-0 md:shrink">
            <button
              type="button"
              disabled={isBusy}
              onClick={() => dispatch({ type: "launch", agent: story.agent })}
              aria-label={
                isBusy ? `${name} is working on ${story.title}` : `Run ${name}: ${story.title}`
              }
              className="group flex w-56 items-center gap-2 rounded-card border border-line-subtle bg-surface px-2 py-1.5 text-left enabled:hover:bg-card-raised md:w-full md:border-transparent md:bg-transparent"
            >
              <Tile agent={story.agent} className="size-5 rounded-tile" />
              <span className="flex min-w-0 flex-1 flex-col">
                <span className="truncate text-product-large text-ink">{story.title}</span>
                <span
                  className={`truncate text-product-small ${session === undefined ? "text-ink-tertiary" : labelColors[session.status]}`}
                >
                  {session === undefined ? name : `${name} · ${labels[session.status]}`}
                </span>
              </span>
              {isBusy ? null : (
                <span className="grid size-5 shrink-0 place-items-center rounded-full bg-ink text-surface transition-transform group-hover:scale-110">
                  <Play aria-hidden="true" className="size-2.5 translate-x-px fill-current" />
                </span>
              )}
            </button>
          </li>
        );
      })}
    </ul>
  );
}
