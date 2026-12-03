import { Tile } from "./tile";

const plugins = [
  { name: "Focus", grant: "Alerts", initials: "FO" },
  { name: "Breaks", grant: "Alerts", initials: "BR" },
  { name: "Releases", grant: "api.github.com", initials: "RE" },
];

const indicators = [
  { label: "Focus", value: "18:42" },
  { label: "Next break", value: "42:10" },
];

export function PluginsMockup() {
  return (
    <div className="flex flex-col gap-3">
      <ul className="flex flex-col gap-3">
        {plugins.map((plugin) => (
          <li key={plugin.name} className="flex items-center gap-2">
            <Tile initials={plugin.initials} tone="bloom" />
            <span className="text-button-small">{plugin.name}</span>
            <span className="truncate font-mono text-body-small text-notch-ink-muted">
              {plugin.grant}
            </span>
            <span className="ml-auto flex h-4 w-7 shrink-0 items-center justify-end rounded-full bg-mint-500 p-0.5">
              <span className="size-3 rounded-full bg-notch-ink" />
            </span>
          </li>
        ))}
      </ul>
      <ul className="flex flex-wrap gap-1.5 border-t border-notch-line pt-3">
        {indicators.map((indicator) => (
          <li
            key={indicator.label}
            className="flex gap-1.5 rounded-full border border-notch-line px-2 text-body-small"
          >
            <span className="text-notch-ink-muted">{indicator.label}</span>
            <span className="tabular-nums">{indicator.value}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
