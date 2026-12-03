import { Logo } from "../../_components/logo";
import { adapterNamed } from "../../_data/adapters";

const claude = adapterNamed("claude");

const codex = adapterNamed("codex");

const tile = "size-5 rounded-md";

const secondary = "text-body-small text-notch-ink-muted";

const sessions = [
  { adapter: claude, title: "Fix the flaky notch tests", trailing: "4 min" },
  { adapter: codex, title: "Name sessions after the prompt", trailing: "Done" },
];

export function PeekMockup() {
  return (
    <div className="flex flex-col gap-2.5">
      <div className="flex items-center gap-2">
        <span className={secondary}>Grouped by</span>
        <span className="ml-auto flex rounded-md bg-notch-raised p-0.5 text-eyebrow-small">
          <span className="px-2 py-0.5 text-notch-ink-muted">Agent</span>
          <span className="rounded-sm bg-notch-ink px-2 py-0.5 text-black">Project</span>
        </span>
      </div>
      <div className="flex items-center gap-2">
        <Logo name={claude.name} logo={claude.logo} colors={claude.colors} className={tile} />
        <span className={secondary}>{claude.name}</span>
        <span className="ml-auto font-mono text-eyebrow-small text-notch-ink-muted">
          5 h 62% · week 31%
        </span>
      </div>
      <p className="flex items-baseline gap-2 border-t border-notch-line pt-2.5">
        <span className="text-button-small">blossom</span>
        <span className={secondary}>main · 2</span>
      </p>
      <ul className="flex flex-col gap-1">
        {sessions.map((session) => (
          <li
            key={session.title}
            className="-mx-2 flex items-center gap-2 rounded-md px-2 py-1 text-body-small first:bg-notch-raised"
          >
            <Logo
              name={session.adapter.name}
              logo={session.adapter.logo}
              colors={session.adapter.colors}
              className={tile}
            />
            <span className="truncate">{session.title}</span>
            <span className="ml-auto shrink-0 font-mono text-eyebrow-small text-notch-ink-muted">
              {session.trailing}
            </span>
          </li>
        ))}
      </ul>
      <p className="flex items-baseline gap-2">
        <span className="text-notch-ink-muted">›</span>
        <span className="text-button-small">atlas</span>
        <span className={secondary}>1 session, done yesterday</span>
      </p>
    </div>
  );
}
