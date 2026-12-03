import { Tile } from "./tile";

const stages = [
  { name: "Build", bar: "bg-notch-ink" },
  { name: "Test", bar: "bg-notch-ink" },
  { name: "Package", bar: "origin-left animate-fill bg-notch-ink" },
  { name: "Deploy", bar: "" },
];

export function PipelineMockup() {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2">
        <Tile initials="CI" tone="mint" />
        <span className="text-button-small">CI</span>
        <span className="font-mono text-body-small text-notch-ink-muted">main</span>
        <span className="ml-auto font-mono text-body-small text-notch-ink-muted">Package</span>
      </div>
      <ol className="grid grid-cols-4 gap-1.5">
        {stages.map((stage) => (
          <li key={stage.name} className="flex flex-col gap-1.5">
            <span className="block h-1.5 overflow-hidden rounded-full bg-notch-raised">
              <span className={`block size-full rounded-full ${stage.bar}`} />
            </span>
            <span className="font-mono text-eyebrow-small text-notch-ink-muted">{stage.name}</span>
          </li>
        ))}
      </ol>
      <div className="flex items-center gap-2 border-t border-notch-line pt-3 text-body-small text-notch-ink-muted">
        <Tile initials="CI" tone="mint" />
        feature/stages
        <span className="ml-auto rounded-full border border-ember-500/50 px-2 font-mono text-eyebrow-small text-ember-500 uppercase">
          Failed at Package
        </span>
      </div>
    </div>
  );
}
