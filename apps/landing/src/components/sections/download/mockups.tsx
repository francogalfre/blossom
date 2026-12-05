import { Mark } from "@/components/ui/mark";
import { brewInstallCommand } from "./data";

const connectedAgents = ["Claude Code", "OpenCode", "GitHub Actions"];

const ecosystemEntries = [
  { name: "Claude Code", kind: "Adapter", initials: "CC" },
  { name: "OpenCode", kind: "Adapter", initials: "OC" },
  { name: "GitHub Actions", kind: "Pipelines", initials: "GA" },
  { name: "Focus timer", kind: "Plugin", initials: "FT" },
];

export function DesktopMockup() {
  return (
    <div aria-hidden="true" className="flex h-full w-full flex-col items-center px-5">
      <div className="h-5 w-36 rounded-b-window bg-black" />
      <div className="mt-1.5 w-full max-w-[270px] rounded-window bg-surface p-3 shadow-window">
        <div className="flex items-center gap-2">
          <Mark className="size-3.5 text-ink" />
          <span className="text-caption text-ink-secondary">Blossom</span>
          <span className="ml-auto rounded-full border border-line-strong px-1.5 py-0.5 text-caption text-ink-secondary">
            Working
          </span>
        </div>
        <p className="mt-2 truncate text-small text-ink">Fix the flaky notch tests</p>
        <div className="mt-2 flex items-center gap-2 rounded-card bg-card px-2 py-1.5">
          <span className="truncate font-mono text-caption text-ink-secondary">reducer.rs</span>
          <span className="ml-auto flex shrink-0 items-center gap-1 font-mono text-caption">
            <span className="rounded-card bg-added-surface px-1 text-added">+12</span>
            <span className="rounded-card bg-removed-surface px-1 text-removed">−4</span>
          </span>
        </div>
      </div>
      <div className="mt-3 flex w-full flex-1 flex-col overflow-hidden rounded-window bg-surface shadow-window">
        <div className="flex items-center gap-1.5 border-b border-line-subtle px-3 py-2">
          <span className="size-2 rounded-full bg-dot" />
          <span className="size-2 rounded-full bg-dot" />
          <span className="size-2 rounded-full bg-dot" />
          <span className="ml-2 truncate font-mono text-caption text-ink-tertiary">reducer.rs</span>
        </div>
        <div className="flex flex-col gap-1 p-3">
          <div className="flex items-center gap-2 rounded-card bg-removed-surface px-2 py-1">
            <span className="w-2 shrink-0 text-center font-mono text-caption text-removed">−</span>
            <span className="h-1.5 w-3/5 rounded-full bg-line-strong" />
          </div>
          <div className="flex items-center gap-2 rounded-card bg-added-surface px-2 py-1">
            <span className="w-2 shrink-0 text-center font-mono text-caption text-added">+</span>
            <span className="h-1.5 w-2/3 rounded-full bg-line-strong" />
          </div>
          <div className="flex items-center gap-2 px-2 py-1">
            <span className="w-2 shrink-0" />
            <span className="h-1.5 w-1/2 rounded-full bg-line" />
          </div>
          <div className="flex items-center gap-2 px-2 py-1">
            <span className="w-2 shrink-0" />
            <span className="h-1.5 w-2/5 rounded-full bg-line" />
          </div>
        </div>
      </div>
    </div>
  );
}

export function TerminalMockup() {
  return (
    <div aria-hidden="true" className="flex h-full w-full items-center justify-center px-5">
      <div className="w-full overflow-hidden rounded-window bg-surface shadow-window">
        <div className="flex items-center gap-1.5 border-b border-line-subtle px-3 py-2">
          <span className="size-2 rounded-full bg-dot" />
          <span className="size-2 rounded-full bg-dot" />
          <span className="size-2 rounded-full bg-dot" />
          <span className="ml-2 text-caption text-ink-tertiary">zsh</span>
        </div>
        <div className="flex flex-col gap-1.5 p-3.5 font-mono text-caption">
          <p className="flex items-center gap-2 text-ink">
            <span className="text-ink-tertiary">$</span>
            <span className="truncate">{brewInstallCommand}</span>
          </p>
          <p className="text-ink-secondary">==&gt; Pouring Blossom</p>
          <p className="text-ink-secondary">==&gt; Connecting agents</p>
          {connectedAgents.map((agent) => (
            <p key={agent} className="flex items-center gap-2 text-ink">
              <span className="text-added">✓</span>
              {agent}
            </p>
          ))}
        </div>
      </div>
    </div>
  );
}

export function EcosystemMockup() {
  return (
    <div aria-hidden="true" className="flex h-full w-full flex-col justify-center gap-2 px-5">
      {ecosystemEntries.map((entry) => (
        <div
          key={entry.name}
          className="flex items-center gap-2.5 rounded-card border border-line-subtle bg-surface px-3 py-2.5"
        >
          <span className="grid size-6 shrink-0 place-items-center rounded-card bg-card-raised text-caption text-ink">
            {entry.initials}
          </span>
          <span className="truncate text-small text-ink">{entry.name}</span>
          <span className="ml-auto shrink-0 rounded-full border border-line px-2 py-0.5 text-caption text-ink-secondary">
            {entry.kind}
          </span>
        </div>
      ))}
    </div>
  );
}
