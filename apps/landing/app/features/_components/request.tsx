import { Tile } from "./tile";

const button = "grid h-8 flex-1 place-content-center rounded-md text-button-small";

const lines = [
  { sign: "−", text: "let count = 0;", tone: "bg-ember-500/12 text-ember-500" },
  { sign: "+", text: "let count = sessions.len();", tone: "bg-mint-500/12 text-mint-500" },
  { sign: "+", text: "badge.update(count);", tone: "bg-mint-500/12 text-mint-500" },
];

export function RequestMockup() {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2">
        <Tile initials="BO" tone="violet" />
        <span className="truncate text-button-small">Borealis needs permission</span>
        <span className="ml-auto flex shrink-0 items-center gap-1.5 rounded-full border border-sun-500/50 px-2 font-mono text-eyebrow-small text-sun-500 uppercase">
          <span className="size-1.5 animate-blink rounded-full bg-sun-500" />
          Needs you
        </span>
      </div>
      <div className="overflow-hidden rounded-md border border-notch-line bg-notch-raised font-mono text-eyebrow-small">
        <p className="flex items-center gap-2 px-2 py-1">
          reducer.rs
          <span className="ml-auto text-mint-500">+2</span>
          <span className="text-ember-500">−1</span>
        </p>
        {lines.map((line) => (
          <p key={line.text} className={`flex gap-1.5 px-2 ${line.tone}`}>
            <span>{line.sign}</span>
            {line.text}
          </p>
        ))}
      </div>
      <div className="flex gap-2">
        <span className={`${button} bg-notch-ink text-black`}>Allow once</span>
        <span className={`${button} bg-notch-raised`}>Reject</span>
      </div>
      <div className="flex items-center gap-2 border-t border-notch-line pt-3 text-body-small text-notch-ink-muted">
        <Tile initials="ME" tone="sky" />
        Meridian is also waiting
      </div>
    </div>
  );
}
