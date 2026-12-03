import { Tile } from "./tile";

const keycap =
  "rounded-sm border border-notch-line px-1.5 font-mono text-eyebrow-small text-notch-ink-muted";

const heading = "font-mono text-eyebrow-small text-notch-ink-muted uppercase";

export function CommandMockup() {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2 rounded-md bg-notch-raised px-2 py-1.5">
        <span className="text-body-base">test</span>
        <span className="h-4 w-px animate-blink bg-notch-ink" />
        <span className={`ml-auto ${keycap}`}>⌥ Space</span>
      </div>
      <p className={heading}>Waiting for you</p>
      <div className="-mx-2 flex items-center gap-2 rounded-md bg-notch-raised px-2 py-1.5 text-body-small">
        <Tile initials="BO" tone="violet" />
        Run the test suite?
        <span className={`ml-auto ${keycap}`}>⏎</span>
      </div>
      <p className={heading}>Commands</p>
      <div className="flex items-center gap-2 text-body-small text-notch-ink-muted">
        <Tile initials="TA" tone="bloom" />
        Tally: count the tests
      </div>
    </div>
  );
}
