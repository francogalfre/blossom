export type AgentKey = "claude" | "codex" | "opencode" | "gemini" | "cursor";

export type DiffLine = {
  kind: "context" | "removed" | "added";
  number: number;
  text: string;
};

export type Request =
  | { kind: "edit"; title: string; file: string; lines: readonly DiffLine[] }
  | { kind: "command"; title: string; command: readonly string[] }
  | { kind: "question"; title: string; options: readonly string[] };

type Phase =
  | { kind: "step"; after: number; step: string; output: string }
  | { kind: "request"; after: number; request: Request }
  | { kind: "finish"; after: number; outcome: "done" | "failed"; output: string };

export type Story = {
  agent: AgentKey;
  title: string;
  repository: string;
  branch: string;
  file: string;
  phases: readonly Phase[];
};

const statusDiff: readonly DiffLine[] = [
  { kind: "context", number: 41, text: "pub fn status(of session: &Session) -> Status {" },
  { kind: "removed", number: 42, text: "    session.status.clone()" },
  { kind: "added", number: 42, text: "    match session.request {" },
  { kind: "added", number: 43, text: "        Some(_) => Status::NeedsYou," },
  { kind: "added", number: 44, text: "        None => Status::Working," },
  { kind: "added", number: 45, text: "    }" },
  { kind: "context", number: 46, text: "}" },
];

export const stories: readonly Story[] = [
  {
    agent: "claude",
    title: "Refactor the notch reducer",
    repository: "blossom",
    branch: "notch/reducer",
    file: "session/status.rs",
    phases: [
      {
        kind: "step",
        after: 1,
        step: "Read the specification",
        output: "reading documentation/product/notch.md",
      },
      {
        kind: "step",
        after: 2,
        step: "Write the tests",
        output: "writing three tests in crates/application",
      },
      {
        kind: "request",
        after: 2,
        request: {
          kind: "edit",
          title: "Edit session/status.rs",
          file: "session/status.rs",
          lines: statusDiff,
        },
      },
      { kind: "step", after: 1, step: "Run the tests", output: "running 62 tests" },
      { kind: "finish", after: 3, outcome: "done", output: "62 passed" },
    ],
  },
  {
    agent: "codex",
    title: "Fix the flaky notch tests",
    repository: "blossom",
    branch: "main",
    file: "tests/notch.swift",
    phases: [
      { kind: "step", after: 1, step: "Find the flaky test", output: "searching apps/macos/tests" },
      {
        kind: "request",
        after: 3,
        request: {
          kind: "command",
          title: "Run the test suite",
          command: ["cd apps/macos", "bun run test --filter notch"],
        },
      },
      { kind: "step", after: 1, step: "Run the test suite", output: "test 118/240" },
      { kind: "finish", after: 4, outcome: "done", output: "240 passed" },
    ],
  },
  {
    agent: "opencode",
    title: "Document the wire protocol",
    repository: "blossom",
    branch: "docs/protocol",
    file: "architecture/protocol.md",
    phases: [
      {
        kind: "step",
        after: 1,
        step: "Read the protocol crate",
        output: "reading crates/protocol",
      },
      {
        kind: "step",
        after: 3,
        step: "Write the guide",
        output: "writing architecture/protocol.md",
      },
      { kind: "finish", after: 3, outcome: "done", output: "+84 −12" },
    ],
  },
  {
    agent: "gemini",
    title: "Store the settings",
    repository: "blossom",
    branch: "settings/storage",
    file: "configuration/storage.rs",
    phases: [
      {
        kind: "step",
        after: 1,
        step: "Read the configuration",
        output: "reading crates/infrastructure",
      },
      {
        kind: "request",
        after: 2,
        request: {
          kind: "question",
          title: "Which format should the settings use?",
          options: ["TOML", "JSON"],
        },
      },
      { kind: "step", after: 1, step: "Write the storage", output: "writing storage.rs" },
      { kind: "finish", after: 3, outcome: "done", output: "+40 −3" },
    ],
  },
  {
    agent: "cursor",
    title: "Upgrade the toolchain",
    repository: "blossom",
    branch: "build/toolchain",
    file: "rust-toolchain.toml",
    phases: [
      { kind: "step", after: 1, step: "Bump the toolchain", output: "editing rust-toolchain.toml" },
      { kind: "step", after: 2, step: "Build the core", output: "compiling blossom-domain" },
      { kind: "finish", after: 3, outcome: "failed", output: "error[E0658]: unstable feature" },
    ],
  },
];

export const autoplay: readonly { agent: AgentKey; at: number }[] = [
  { agent: "claude", at: 1 },
  { agent: "opencode", at: 2 },
  { agent: "codex", at: 6 },
];
