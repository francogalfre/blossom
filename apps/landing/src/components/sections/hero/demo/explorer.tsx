import {
  Blocks,
  ChevronDown,
  ChevronRight,
  FileCode,
  Files,
  Folder,
  GitBranch,
  Search,
} from "lucide-react";
import { Launcher } from "./launcher";
import type { DemoAction, DemoState } from "./state";

type ExplorerProps = {
  state: DemoState;
  dispatch: (action: DemoAction) => void;
};

type Entry = {
  name: string;
  depth: number;
  kind: "open" | "closed" | "file";
};

const tree: readonly Entry[] = [
  { name: "adapters", depth: 0, kind: "closed" },
  { name: "apps", depth: 0, kind: "closed" },
  { name: "crates", depth: 0, kind: "open" },
  { name: "domain", depth: 1, kind: "open" },
  { name: "session", depth: 2, kind: "open" },
  { name: "status.rs", depth: 3, kind: "file" },
];

const depthPadding = ["pl-2", "pl-5", "pl-8", "pl-11"];

function Heading({ label, isOpen }: { label: string; isOpen: boolean }) {
  const Chevron = isOpen ? ChevronDown : ChevronRight;
  return (
    <p className="flex items-center gap-1 px-1 text-product-small font-semibold tracking-wide text-ink-secondary uppercase">
      <Chevron aria-hidden="true" className="size-3.5" />
      {label}
    </p>
  );
}

export function Explorer({ state, dispatch }: ExplorerProps) {
  return (
    <div className="flex min-h-0 flex-col gap-2 overflow-hidden border-r border-line-subtle bg-card px-2 pt-2 pb-2.5">
      <span
        aria-hidden="true"
        className="flex items-center justify-center gap-4 pb-1 text-ink-tertiary"
      >
        <span className="grid size-7 place-items-center rounded-card bg-card-raised text-ink">
          <Files className="size-4" />
        </span>
        <Search className="size-4" />
        <GitBranch className="size-4" />
        <Blocks className="size-4" />
      </span>
      <div aria-hidden="true" className="flex flex-col gap-0.5">
        <Heading label="blossom" isOpen />
        <ul className="flex flex-col text-product-large text-ink-secondary">
          {tree.map((entry) => (
            <li
              key={entry.name}
              className={`flex h-6 items-center gap-1.5 rounded-key ${depthPadding[entry.depth]} ${entry.kind === "file" ? "bg-card-raised text-ink" : ""}`}
            >
              {entry.kind === "file" ? (
                <FileCode className="size-3.5 text-syntax-keyword" />
              ) : (
                <>
                  {entry.kind === "open" ? (
                    <ChevronDown className="size-3.5" />
                  ) : (
                    <ChevronRight className="size-3.5" />
                  )}
                  <Folder className="size-3.5" />
                </>
              )}
              {entry.name}
            </li>
          ))}
        </ul>
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-1.5 overflow-hidden">
        <Heading label="Agents" isOpen />
        <Launcher state={state} dispatch={dispatch} />
      </div>
    </div>
  );
}
