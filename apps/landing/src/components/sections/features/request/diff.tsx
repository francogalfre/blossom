import type { Change } from "./list";

type RequestDiffProps = {
  file: string;
  changes: readonly Change[];
};

export function RequestDiff({ file, changes }: RequestDiffProps) {
  return (
    <div className="overflow-hidden rounded-lg bg-notch-raised py-1 font-mono text-eyebrow-small">
      <p className="px-3">{file}</p>
      {changes.map((change) => (
        <p
          key={change.text}
          className={`flex gap-1.5 truncate px-3 ${change.sign === "+" ? "text-mint-500" : "text-ember-500"}`}
        >
          <span>{change.sign}</span>
          {change.text}
        </p>
      ))}
    </div>
  );
}
