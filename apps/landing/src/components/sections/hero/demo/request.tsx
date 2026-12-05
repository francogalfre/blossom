import type { DemoAction, Session } from "./state";
import { Chip } from "@/components/notch/chip";
import { Keycap } from "@/components/notch/keycap";
import { Tile } from "@/components/notch/tile";
import { adapterNamed } from "@/lib/data/adapters";
import type { Request } from "./story";

type RequestPanelProps = {
  session: Session;
  waiting: readonly Session[];
  showsWhatItDoes: boolean;
  dispatch: (action: DemoAction) => void;
};

const lineColors = {
  context: "text-white/55",
  removed: "bg-failure/12 text-failure",
  added: "bg-success/12 text-success",
};

function Content({ request }: { request: Request }) {
  if (request.kind === "edit") {
    return (
      <div className="overflow-hidden rounded-panel border border-notch-line bg-notch-raised py-1 font-mono text-product-small">
        {request.lines.map((line) => (
          <p
            key={`${line.number} ${line.kind}`}
            className={`flex gap-2.5 px-3 ${lineColors[line.kind]}`}
          >
            <span className="w-4 shrink-0 text-right tabular-nums text-white/30">
              {line.number}
            </span>
            <span className="truncate whitespace-pre">{line.text}</span>
          </p>
        ))}
      </div>
    );
  }
  if (request.kind === "command") {
    return (
      <div className="rounded-panel border border-notch-line bg-notch-raised px-3 py-2 font-mono text-product text-white">
        {request.command.map((line) => (
          <p key={line}>{line}</p>
        ))}
      </div>
    );
  }
  return null;
}

export function RequestPanel({ session, waiting, showsWhatItDoes, dispatch }: RequestPanelProps) {
  const request = session.request;
  const agent = session.story.agent;
  if (request === undefined) {
    return null;
  }
  const next = waiting[0];
  return (
    <div className="flex flex-col">
      <div className="flex flex-col gap-3 px-4 pb-3">
        <div className="flex items-center gap-2.5">
          <Tile agent={agent} className="size-8 rounded-panel" />
          <span className="flex min-w-0 flex-1 flex-col">
            <span className="truncate text-product-large font-semibold text-white">
              {adapterNamed(agent).name}{" "}
              {request.kind === "question" ? "asks you" : "needs permission"}
            </span>
            <span className="truncate text-product-small text-white/55">{request.title}</span>
          </span>
          <Chip status="needs" />
        </div>
        {showsWhatItDoes ? <Content request={request} /> : null}
        {request.kind === "question" ? (
          <div className="grid grid-cols-2 gap-2">
            {request.options.map((option, index) => (
              <button
                key={option}
                type="button"
                onClick={() => dispatch({ type: "answer", agent, answer: `chose ${option}` })}
                className="flex items-center justify-center gap-2 rounded-panel border border-notch-line bg-notch-raised py-2 text-product font-medium text-white hover:bg-white/10"
              >
                {option} <Keycap>{index + 1}</Keycap>
              </button>
            ))}
          </div>
        ) : (
          <div className="grid grid-cols-2 gap-2">
            <button
              type="button"
              onClick={() => dispatch({ type: "answer", agent, answer: "allowed" })}
              className="flex items-center justify-center gap-2 rounded-panel bg-white py-2 text-product font-semibold text-black hover:bg-white/85"
            >
              Allow <Keycap>A</Keycap>
            </button>
            <button
              type="button"
              onClick={() => dispatch({ type: "answer", agent, answer: "reject" })}
              className="flex items-center justify-center gap-2 rounded-panel border border-notch-line bg-notch-raised py-2 text-product font-semibold text-white hover:bg-white/10"
            >
              Reject <Keycap>D</Keycap>
            </button>
          </div>
        )}
      </div>
      {next !== undefined ? (
        <button
          type="button"
          onClick={() => dispatch({ type: "postpone", agent })}
          className="flex items-center gap-2.5 border-t border-notch-line px-4 py-2 text-left text-product text-white/60 hover:text-white"
        >
          <Tile agent={next.story.agent} />
          <span className="flex-1 truncate">
            {adapterNamed(next.story.agent).name} is also waiting
          </span>
          <Keycap>Tab</Keycap>
        </button>
      ) : null}
      <div className="flex items-center justify-between gap-3 border-t border-notch-line px-4 py-2 text-product-small text-white/45">
        <span className="truncate">Keys answer once you hover or click</span>
        <button
          type="button"
          onClick={() => dispatch({ type: "postpone", agent })}
          className="flex shrink-0 items-center gap-1.5 hover:text-white"
        >
          <Keycap>esc</Keycap> later
        </button>
      </div>
    </div>
  );
}
