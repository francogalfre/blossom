import { Logo } from "../../_components/logo";
import { claude } from "../../_data/adapters";

const button = "grid h-7 flex-1 place-content-center rounded-md text-button-small";

const lines = ["w-2/3", "w-1/2", "w-3/4", "w-2/5"];

export function Screen() {
  return (
    <div
      role="img"
      aria-label="A screen with the notch open on a permission request of Claude Code, with Reject and Allow, while the editor under it keeps the caret."
      className="relative mx-auto flex h-80 w-full max-w-sm flex-col lg:w-96 overflow-hidden rounded-xl border border-line-strong bg-surface"
    >
      <div
        aria-hidden="true"
        className="mx-auto flex w-64 flex-col gap-2.5 rounded-b-3xl bg-notch px-4 pt-3 pb-4 text-notch-ink"
      >
        <span className="mx-auto block h-1.5 w-14 rounded-full bg-notch-raised" />
        <div className="flex items-center gap-2">
          <Logo name={claude.logo} colors={claude.colors} className="size-6 rounded-md" />
          <span className="text-button-small">{claude.name}</span>
          <span className="ml-auto flex items-center gap-1.5 rounded-full border border-sun-500/50 px-2 font-mono text-eyebrow-small text-sun-500 uppercase">
            <span className="size-1.5 animate-blink rounded-full bg-sun-500" />
            Needs you
          </span>
        </div>
        <p className="text-body-small">Run the test suite?</p>
        <div className="flex gap-2">
          <span className={`${button} bg-notch-raised`}>Reject</span>
          <span className={`${button} bg-notch-ink text-black`}>Allow</span>
        </div>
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
