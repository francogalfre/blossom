import { Logo } from "../../_components/logo";
import { adapterNamed } from "../../_data/adapters";

const button = "grid h-7 flex-1 place-content-center rounded-md text-button-small";

const lines = ["w-2/3", "w-3/4", "w-2/5"];

const row = "flex items-start gap-2 rounded-lg px-2 py-1.5";

const context = "truncate text-eyebrow-small text-notch-ink-muted";

const claude = adapterNamed("claude");

const waiting = [
  {
    adapter: adapterNamed("gemini"),
    sentence: "Gemini CLI waits for a confirmation",
    project: "atlas · Move the routes",
  },
  {
    adapter: adapterNamed("actions"),
    sentence: "CI failed at Test",
    project: "blossom · feature/stages",
  },
];

export function Screen() {
  return (
    <div
      role="img"
      aria-label="A screen with the notch open on the list of what needs you: a permission request of Claude Code with Allow once and Reject, Gemini CLI waiting for a confirmation and a run of GitHub Actions that failed at Test, while the editor under it keeps the caret."
      className="relative mx-auto flex h-112 w-full max-w-sm flex-col overflow-hidden rounded-xl border border-line-strong bg-surface lg:w-96"
    >
      <div
        aria-hidden="true"
        className="mx-auto flex w-72 flex-col gap-1.5 rounded-b-3xl bg-notch px-3 pt-3 pb-3 text-notch-ink"
      >
        <span className="mx-auto block h-1.5 w-14 rounded-full bg-notch-raised" />
        <p className="px-1 text-eyebrow-small text-notch-ink-muted">Needs you · 3</p>
        <div className={`${row} flex-col border border-bloom-400 bg-notch-raised`}>
          <div className="flex w-full items-start gap-2">
            <Logo
              name={claude.name}
              logo={claude.logo}
              colors={claude.colors}
              className="size-5 rounded-md"
            />
            <div className="flex min-w-0 flex-col">
              <span className="text-body-small">Claude Code needs permission</span>
              <span className={context}>blossom · Fix the flaky tests</span>
            </div>
            <span className="ml-auto text-eyebrow-small text-notch-ink-muted">now</span>
          </div>
          <code className="w-full rounded-md bg-notch-raised px-2 py-1 font-mono text-eyebrow-small text-notch-ink-muted">
            bun run test
          </code>
          <div className="flex w-full gap-1.5">
            <span className={`${button} bg-notch-ink text-black`}>Allow once</span>
            <span className={`${button} border border-notch-line`}>Reject</span>
          </div>
        </div>
        {waiting.map((item) => (
          <div key={item.sentence} className={row}>
            <Logo
              name={item.adapter.name}
              logo={item.adapter.logo}
              colors={item.adapter.colors}
              className="size-5 rounded-md"
            />
            <div className="flex min-w-0 flex-col">
              <span className="text-body-small">{item.sentence}</span>
              <span className={context}>{item.project}</span>
            </div>
          </div>
        ))}
      </div>
      <div aria-hidden="true" className="mt-auto flex flex-col gap-3 p-6">
        {lines.map((width) => (
          <span key={width} className={`h-2 rounded-full bg-action-strong ${width}`} />
        ))}
        <span className="flex items-center gap-1">
          <span className="h-2 w-1/4 rounded-full bg-action-strong" />
          <span className="h-4 w-0.5 animate-blink bg-bloom-500" />
        </span>
      </div>
    </div>
  );
}
