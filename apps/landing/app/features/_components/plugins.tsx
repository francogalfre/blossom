import { Tile } from "./tile";

const plugins = [
  { name: "Releases", grant: "api.github.com", initials: "RE", isOn: true },
  { name: "Status", grant: "www.githubstatus.com", initials: "ST", isOn: true },
  { name: "Tally", grant: "Asks for nothing", initials: "TA", isOn: false },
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
            <span
              className={`ml-auto flex h-4 w-7 shrink-0 items-center rounded-full p-0.5 ${plugin.isOn ? "justify-end bg-mint-500" : "bg-notch-raised"}`}
            >
              <span className="size-3 rounded-full bg-notch-ink" />
            </span>
          </li>
        ))}
      </ul>
      <div className="flex items-center gap-2 border-t border-notch-line pt-3 text-body-small text-notch-ink-muted">
        <span className="size-1.5 rounded-full bg-mint-500" />
        Releases: a new version is out
      </div>
    </div>
  );
}
