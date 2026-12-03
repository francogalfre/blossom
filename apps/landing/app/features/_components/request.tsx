import { Tile } from "./tile";

const button = "grid h-8 flex-1 place-content-center rounded-md text-button-small";

export function RequestMockup() {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2">
        <Tile initials="BO" tone="violet" />
        <span className="text-button-small">Borealis</span>
        <span className="ml-auto flex items-center gap-1.5 rounded-full border border-sun-500/50 px-2 font-mono text-eyebrow-small text-sun-500 uppercase">
          <span className="size-1.5 animate-blink rounded-full bg-sun-500" />
          Needs you
        </span>
      </div>
      <p className="text-body-base">Run the test suite?</p>
      <code className="rounded-md bg-notch-raised px-2 py-1 font-mono text-body-small text-notch-ink-muted">
        bun run test
      </code>
      <div className="flex gap-2">
        <span className={`${button} bg-notch-raised`}>Reject</span>
        <span className={`${button} bg-notch-ink text-black`}>Allow</span>
      </div>
      <div className="flex items-center gap-2 border-t border-notch-line pt-3 text-body-small text-notch-ink-muted">
        <Tile initials="ME" tone="sky" />
        Meridian waits behind it
      </div>
    </div>
  );
}
