import { Logo } from "@/components/ui/logo";
import { featured } from "@/lib/data/adapters";
import type { ShowcaseVisual } from "./data";

const diffLineStyles = {
  context: "text-ink-secondary",
  removed: "bg-removed-surface text-removed",
  added: "bg-added-surface text-added",
};

type Status = "Needs you" | "Working" | "Done" | "Passed" | "Running";

const statusStyles: Record<Status, string> = {
  "Needs you": "border-accent/40 text-accent",
  Working: "border-line text-ink-secondary",
  Done: "border-added/40 text-added",
  Passed: "border-added/40 text-added",
  Running: "border-accent/40 text-accent",
};

const requestDiff = [
  { kind: "context", number: 18, text: "pub fn panel(of request: &Request) -> Panel {" },
  { kind: "removed", number: 19, text: "    Panel::peek()" },
  { kind: "added", number: 19, text: "    Panel::request(request.content())" },
  { kind: "added", number: 20, text: "        .withoutTheKeyboard()" },
  { kind: "context", number: 21, text: "}" },
] satisfies { kind: keyof typeof diffLineStyles; number: number; text: string }[];

const inboxRows = [
  {
    identifier: "claude",
    title: "Refactor the notch reducer",
    context: "notch/reducer · session/status.rs",
    status: "Needs you",
    trailing: "+52 -0",
  },
  {
    identifier: "codex",
    title: "Install the hooks of Codex",
    context: "worktree/hooks · hooks.json",
    status: "Working",
    trailing: "4 steps",
  },
  {
    identifier: "opencode",
    title: "Test the plugin host",
    context: "worktree/host · host.rs",
    status: "Done",
    trailing: "+18 -4",
  },
  {
    identifier: "gemini",
    title: "Document the wire protocol",
    context: "docs/protocol.md",
    status: "Working",
    trailing: "2 steps",
  },
] satisfies {
  identifier: string;
  title: string;
  context: string;
  status: Status;
  trailing: string;
}[];

const terminalLines = [
  { kind: "command", text: "brew install galfrevn/blossom/blossom" },
  { kind: "output", text: "==> Pouring blossom 0.9.0" },
  { kind: "output", text: "==> /opt/homebrew/bin/blossom" },
  { kind: "command", text: "blossom hooks install claude" },
  { kind: "output", text: "merged 4 hooks into settings.json" },
  { kind: "command", text: "blossom status" },
] satisfies { kind: "command" | "output"; text: string }[];

const telemetryRows = [
  { agent: "claude", state: "needs you", detail: "1 request" },
  { agent: "codex", state: "working", detail: "hooks.json" },
  { agent: "opencode", state: "done", detail: "+52 -0" },
];

const pipelineStages = [
  { name: "build", duration: "1m 12s", status: "Passed" },
  { name: "test", duration: "3m 40s", status: "Passed" },
  { name: "deploy", duration: "now", status: "Running" },
] satisfies { name: string; duration: string; status: Status }[];

const reviewRows = [
  { number: 412, title: "Review the notch reducer" },
  { number: 409, title: "Fix the hook installer" },
  { number: 405, title: "Document the plugin host" },
] satisfies { number: number; title: string }[];

function adapterOf(identifier: string) {
  const adapter = featured.find((candidate) => candidate.identifier === identifier);

  if (adapter === undefined) {
    throw new Error(`The landing lists no adapter named ${identifier}`);
  }

  return adapter;
}

function WindowBar({ title }: { title: string }) {
  return (
    <div className="flex h-9 shrink-0 items-center gap-1.5 border-b border-line-subtle px-3.5">
      <span className="size-2.5 rounded-full bg-dot" />
      <span className="size-2.5 rounded-full bg-dot" />
      <span className="size-2.5 rounded-full bg-dot" />
      <span className="ml-1.5 truncate text-product text-ink-secondary">{title}</span>
    </div>
  );
}

function StatusChip({ status }: { status: Status }) {
  return (
    <span
      className={`shrink-0 rounded-full border px-2 py-0.5 text-product-small ${statusStyles[status]}`}
    >
      {status}
    </span>
  );
}

function RequestsMockup() {
  const agent = adapterOf("claude");

  return (
    <div className="flex w-full max-w-[34rem] flex-col overflow-hidden rounded-window bg-surface shadow-window">
      <WindowBar title="Request" />
      <div className="flex flex-col gap-2.5 p-3 sm:gap-3 sm:p-4">
        <div className="flex items-center gap-2">
          <Logo
            name={agent.name}
            logo={agent.logo}
            colors={agent.colors}
            picture={agent.picture}
            className="size-6 rounded-panel"
          />
          <span className="text-product text-ink">{agent.name}</span>
          <StatusChip status="Needs you" />
          <span className="ml-auto text-product-small tabular-nums text-ink-tertiary">2m</span>
        </div>
        <div className="flex items-center gap-2">
          <p className="truncate text-product-large text-ink">Write session/status.rs</p>
          <span className="shrink-0 text-product-small tabular-nums text-added">+52</span>
          <span className="shrink-0 text-product-small tabular-nums text-removed">-0</span>
        </div>
        <div className="overflow-hidden rounded-panel border border-line-subtle font-mono text-product">
          {requestDiff.map((line) => (
            <p key={line.text} className={`flex gap-3 px-3 py-0.5 ${diffLineStyles[line.kind]}`}>
              <span className="w-5 shrink-0 text-right tabular-nums text-ink-tertiary">
                {line.number}
              </span>
              <span className="truncate">{line.text}</span>
            </p>
          ))}
        </div>
        <div className="grid grid-cols-2 gap-2">
          <span className="flex items-center justify-between rounded-panel bg-ink px-3 py-2 text-product text-surface">
            Allow
            <span className="rounded-card border border-surface/25 px-1.5 py-0.5 font-mono text-product-small">
              A
            </span>
          </span>
          <span className="flex items-center justify-between rounded-panel bg-card-raised px-3 py-2 text-product text-ink">
            Reject
            <span className="rounded-card border border-line px-1.5 py-0.5 font-mono text-product-small text-ink-secondary">
              R
            </span>
          </span>
        </div>
        <p className="flex items-center gap-1.5 text-product-small text-ink-tertiary">
          <span className="rounded-card border border-line px-1.5 py-0.5 font-mono text-ink-secondary">
            esc
          </span>
          later
        </p>
      </div>
    </div>
  );
}

function SessionsMockup() {
  return (
    <div className="flex w-full max-w-[40rem] flex-col overflow-hidden rounded-window bg-surface shadow-window">
      <WindowBar title="Needs you" />
      <div className="flex items-center gap-2 border-b border-line-subtle bg-card px-3.5 py-2">
        <div className="flex items-center gap-1">
          {featured.map((agent) => (
            <Logo
              key={agent.identifier}
              name={agent.name}
              logo={agent.logo}
              colors={agent.colors}
              picture={agent.picture}
              className="size-5 rounded-panel"
            />
          ))}
        </div>
        <span className="ml-auto shrink-0 text-product-small text-ink-tertiary">
          3 working · 1 request
        </span>
      </div>
      <div className="flex flex-col gap-1 p-2.5">
        {inboxRows.map((row) => {
          const agent = adapterOf(row.identifier);

          return (
            <div
              key={row.title}
              className="flex items-center gap-2.5 rounded-panel bg-card-soft px-2.5 py-2"
            >
              <Logo
                name={agent.name}
                logo={agent.logo}
                colors={agent.colors}
                picture={agent.picture}
                className="size-6 rounded-panel"
              />
              <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                <p className="truncate text-product text-ink">{row.title}</p>
                <p className="truncate text-product-small text-ink-tertiary">{row.context}</p>
              </div>
              <StatusChip status={row.status} />
              <span className="hidden w-14 shrink-0 text-right text-product-small tabular-nums text-ink-secondary sm:block">
                {row.trailing}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}

function TerminalMockup() {
  return (
    <div className="flex w-full max-w-[36rem] flex-col overflow-hidden rounded-window bg-surface shadow-window">
      <WindowBar title="zsh — blossom" />
      <div className="flex flex-col gap-1 p-4 font-mono text-product">
        {terminalLines.map((line) => (
          <p
            key={line.text}
            className={`truncate ${line.kind === "command" ? "text-ink" : "text-ink-secondary"}`}
          >
            {line.kind === "command" ? <span className="text-ink-tertiary">$ </span> : null}
            {line.text}
          </p>
        ))}
        <div className="flex flex-col gap-1 pt-1">
          {telemetryRows.map((row) => (
            <p key={row.agent} className="grid grid-cols-[4.5rem_4.75rem_minmax(0,1fr)] gap-2">
              <span className="text-ink-secondary">{row.agent}</span>
              <span className="text-ink-tertiary">{row.state}</span>
              <span className="truncate text-right text-ink">{row.detail}</span>
            </p>
          ))}
        </div>
      </div>
    </div>
  );
}

function PluginsMockup() {
  const actions = adapterOf("actions");

  return (
    <div className="grid w-full max-w-[46rem] grid-cols-2 gap-3">
      <div className="col-span-2 flex flex-col gap-2.5 rounded-window bg-surface p-3 shadow-window sm:gap-3 sm:p-4 lg:col-span-1 lg:row-span-2">
        <div className="flex items-center gap-2">
          <Logo
            name={actions.name}
            logo={actions.logo}
            colors={actions.colors}
            picture={actions.picture}
            className="size-6 rounded-panel"
          />
          <span className="truncate text-product text-ink">{actions.name}</span>
          <span className="ml-auto">
            <StatusChip status="Running" />
          </span>
        </div>
        <p className="text-product-small text-ink-tertiary">galfrevn/blossom · main</p>
        <div className="flex flex-col gap-1.5">
          {pipelineStages.map((stage) => (
            <div
              key={stage.name}
              className="flex items-center gap-2 rounded-panel bg-card-soft px-2.5 py-2"
            >
              <span className="text-product text-ink">{stage.name}</span>
              <span className="ml-auto text-product-small tabular-nums text-ink-tertiary">
                {stage.duration}
              </span>
              <StatusChip status={stage.status} />
            </div>
          ))}
        </div>
      </div>
      <div className="flex min-w-0 flex-col gap-2 rounded-window bg-surface p-3 shadow-window sm:gap-2.5 sm:p-4">
        <div className="flex items-center gap-2">
          <span className="truncate text-product text-ink">Pull requests</span>
          <span className="ml-auto shrink-0 rounded-full border border-line px-2 py-0.5 text-product-small tabular-nums text-ink-secondary">
            3
          </span>
        </div>
        <div className="flex flex-col gap-1">
          {reviewRows.map((review) => (
            <p key={review.number} className="flex items-center gap-2 text-product">
              <span className="shrink-0 font-mono text-product-small tabular-nums text-ink-tertiary">
                #{review.number}
              </span>
              <span className="truncate text-ink-secondary">{review.title}</span>
            </p>
          ))}
        </div>
      </div>
      <div className="flex min-w-0 flex-col gap-2 rounded-window bg-surface p-3 shadow-window sm:gap-2.5 sm:p-4">
        <span className="truncate text-product text-ink">Focus timer</span>
        <p className="text-display tabular-nums text-ink">24:59</p>
        <p className="truncate text-product-small text-ink-tertiary">Deep work</p>
      </div>
    </div>
  );
}

type ShowcaseMockupProps = {
  visual: ShowcaseVisual;
};

export function ShowcaseMockup({ visual }: ShowcaseMockupProps) {
  return (
    <div
      aria-hidden="true"
      className="absolute inset-0 flex items-center justify-center p-3 sm:p-6 lg:p-8"
    >
      {visual === "requests" ? <RequestsMockup /> : null}
      {visual === "sessions" ? <SessionsMockup /> : null}
      {visual === "terminal" ? <TerminalMockup /> : null}
      {visual === "plugins" ? <PluginsMockup /> : null}
    </div>
  );
}
