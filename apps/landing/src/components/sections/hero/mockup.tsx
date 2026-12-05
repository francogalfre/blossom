import { Logo } from "@/components/ui/logo";
import { featured } from "@/lib/data/adapters";

const diffLineStyles = {
  context: "text-ink-secondary",
  removed: "bg-removed-surface text-removed",
  added: "bg-added-surface text-added",
};

type SessionState = "Needs you" | "Working" | "Done";

const stateStyles: Record<SessionState, string> = {
  "Needs you": "border-accent/40 text-accent",
  Working: "border-line text-ink-secondary",
  Done: "border-added/40 text-added",
};

const diffLines = [
  { kind: "context", number: 41, text: "pub fn status(of session: &Session) -> Status {" },
  { kind: "removed", number: 42, text: "    session.status.clone()" },
  { kind: "added", number: 42, text: "    match session.request {" },
  { kind: "added", number: 43, text: "        Some(_) => Status::NeedsYou," },
  { kind: "added", number: 44, text: "        None => Status::Working," },
  { kind: "added", number: 45, text: "    }" },
  { kind: "context", number: 46, text: "}" },
  { kind: "context", number: 47, text: "" },
  {
    kind: "context",
    number: 48,
    text: "pub fn attention(of sessions: &[Session]) -> Vec<&Session> {",
  },
  { kind: "removed", number: 49, text: "    sessions.iter().collect()" },
  {
    kind: "added",
    number: 49,
    text: "    let mut ordered: Vec<&Session> = sessions.iter().collect();",
  },
  { kind: "added", number: 50, text: "    ordered.sort_by_key(|session| session.status.rank());" },
  { kind: "added", number: 51, text: "    ordered" },
  { kind: "context", number: 52, text: "}" },
  { kind: "context", number: 53, text: "" },
  { kind: "context", number: 54, text: "impl Status {" },
  { kind: "removed", number: 55, text: "    fn rank(&self) -> u8 {" },
  { kind: "added", number: 55, text: "    pub fn rank(&self) -> u8 {" },
  { kind: "added", number: 56, text: "        match self {" },
  { kind: "added", number: 57, text: "            Status::NeedsYou => 0," },
  { kind: "added", number: 58, text: "            Status::Working => 1," },
  { kind: "added", number: 59, text: "            Status::Failed => 2," },
  { kind: "added", number: 60, text: "            Status::Completed => 3," },
  { kind: "added", number: 61, text: "        }" },
  { kind: "context", number: 62, text: "    }" },
  { kind: "context", number: 63, text: "}" },
] satisfies { kind: keyof typeof diffLineStyles; number: number; text: string }[];

const sessions = [
  {
    identifier: "claude",
    title: "Refactor the notch reducer",
    step: "session/status.rs",
    state: "Needs you",
  },
  {
    identifier: "codex",
    title: "Install the hooks of Codex",
    step: "hooks.json",
    state: "Working",
  },
  {
    identifier: "opencode",
    title: "Test the plugin host",
    step: "host.rs",
    state: "Done",
  },
] satisfies { identifier: string; title: string; step: string; state: SessionState }[];

const telemetry = [
  { agent: "claude", state: "needs you", detail: "1 request" },
  { agent: "codex", state: "working", detail: "hooks.json" },
  { agent: "opencode", state: "done", detail: "+52 -0" },
];

function adapterOf(identifier: string) {
  const adapter = featured.find((candidate) => candidate.identifier === identifier);

  if (adapter === undefined) {
    throw new Error(`The landing lists no adapter named ${identifier}`);
  }

  return adapter;
}

const notchTiles = ["claude", "codex", "opencode"].map(adapterOf);

export function HeroMockup() {
  return (
    <div aria-hidden="true" className="absolute inset-0 overflow-hidden">
      <div className="absolute inset-x-0 top-3 z-20 flex justify-center sm:top-5">
        <div className="flex items-center gap-2 rounded-full bg-black px-2.5 py-1.5 shadow-window">
          <div className="flex items-center gap-1">
            {notchTiles.map((agent) => (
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
          <span className="h-3 w-px bg-white/20" />
          <span className="flex items-center gap-1.5 text-product text-white">
            <span className="size-1.5 rounded-full bg-accent" />
            <span>1 request</span>
          </span>
        </div>
      </div>
      <div className="h-full px-4 pt-16 pb-4 sm:px-8 sm:pt-20 sm:pb-6 lg:px-12 lg:pt-24 lg:pb-8">
        <div className="relative h-full">
          <div className="flex h-full flex-col overflow-hidden rounded-window bg-surface shadow-window">
            <div className="flex h-9 shrink-0 items-center gap-1.5 border-b border-line-subtle px-3.5">
              <span className="size-2.5 rounded-full bg-dot" />
              <span className="size-2.5 rounded-full bg-dot" />
              <span className="size-2.5 rounded-full bg-dot" />
              <span className="mx-auto pr-9 text-product text-ink-secondary">
                blossom — session/status.rs
              </span>
            </div>
            <div className="grid min-h-0 flex-1 grid-cols-1 md:grid-cols-[15rem_minmax(0,1fr)] lg:grid-cols-[15rem_minmax(0,1fr)_18rem]">
              <div className="hidden min-h-0 flex-col gap-1.5 overflow-hidden border-r border-line-subtle bg-card p-2.5 md:flex">
                <p className="px-1.5 pb-0.5 text-product-small text-ink-tertiary">Sessions</p>
                {sessions.map((session) => {
                  const agent = adapterOf(session.identifier);

                  return (
                    <div
                      key={session.title}
                      className="flex items-start gap-2 rounded-panel bg-card-soft px-2 py-2"
                    >
                      <Logo
                        name={agent.name}
                        logo={agent.logo}
                        colors={agent.colors}
                        picture={agent.picture}
                        className="size-5 rounded-panel"
                      />
                      <div className="flex min-w-0 flex-1 flex-col gap-1">
                        <p className="truncate text-product text-ink">{session.title}</p>
                        <div className="flex items-center gap-1.5">
                          <span className="truncate text-product-small text-ink-tertiary">
                            {session.step}
                          </span>
                          <span
                            className={`shrink-0 rounded-full border px-1.5 py-px text-product-small ${stateStyles[session.state]}`}
                          >
                            {session.state}
                          </span>
                        </div>
                      </div>
                    </div>
                  );
                })}
              </div>
              <div className="flex min-h-0 flex-col overflow-hidden">
                <div className="flex shrink-0 items-center gap-2 border-b border-line-subtle px-3.5 py-2">
                  <span className="truncate text-product text-ink">session/status.rs</span>
                  <span className="shrink-0 text-product-small tabular-nums text-added">+52</span>
                  <span className="shrink-0 text-product-small tabular-nums text-removed">-0</span>
                </div>
                <div className="min-h-0 flex-1 overflow-hidden py-2 font-mono text-product">
                  {diffLines.map((line) => (
                    <p
                      key={`${line.number} ${line.kind}`}
                      className={`flex gap-3 px-3.5 py-0.5 ${diffLineStyles[line.kind]}`}
                    >
                      <span className="w-5 shrink-0 text-right tabular-nums text-ink-tertiary">
                        {line.number}
                      </span>
                      <span className="truncate">{line.text}</span>
                    </p>
                  ))}
                </div>
              </div>
              <div className="hidden min-h-0 flex-col gap-3 overflow-hidden border-l border-line-subtle bg-card-soft p-5 lg:flex">
                <p className="text-product-small text-ink-tertiary">What a session changed</p>
                <p className="font-serif text-title text-ink">
                  The notch answers while you keep typing.
                </p>
                <p className="font-serif text-body text-ink-secondary">
                  Three agents work in three worktrees. One of them needs you: its diff waits in the
                  notch, and nothing took the keyboard.
                </p>
              </div>
            </div>
            <div className="flex shrink-0 items-center gap-3 border-t border-line-subtle bg-card px-3.5 py-1.5 text-product-small text-ink-tertiary">
              <span>main</span>
              <span>3 sessions</span>
              <span>1 request</span>
            </div>
          </div>
          <div className="absolute right-3 bottom-3 z-10 w-60 overflow-hidden rounded-window bg-surface shadow-window sm:right-6 sm:bottom-6 sm:w-72">
            <div className="flex h-8 items-center gap-1.5 border-b border-line-subtle px-3">
              <span className="size-2 rounded-full bg-dot" />
              <span className="size-2 rounded-full bg-dot" />
              <span className="size-2 rounded-full bg-dot" />
              <span className="ml-1.5 text-product-small text-ink-secondary">Blossom CLI</span>
            </div>
            <div className="flex flex-col gap-1 p-3 font-mono text-product-small">
              <p className="text-ink">
                <span className="text-ink-tertiary">$ </span>
                blossom status
              </p>
              {telemetry.map((entry) => (
                <p key={entry.agent} className="grid grid-cols-[4rem_4.25rem_minmax(0,1fr)] gap-1">
                  <span className="text-ink-secondary">{entry.agent}</span>
                  <span className="text-ink-tertiary">{entry.state}</span>
                  <span className="truncate text-right text-ink">{entry.detail}</span>
                </p>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
