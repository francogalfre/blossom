export type Status = "working" | "waiting" | "done" | "failed";

export type Step = { label: string; time: string };

export type Request = {
  title: string;
  subject: string;
  replies: Readonly<Record<string, string>>;
};

type View =
  | { kind: "steps"; finished: number; subagents?: number }
  | { kind: "sessions"; other: { title: string; status: Status } }
  | { kind: "waiting"; title: string; detail: string }
  | { kind: "request"; request: Request }
  | { kind: "answer"; request: Request }
  | { kind: "stages"; finished: number };

export type Frame = {
  duration: number;
  status: Status;
  note: string;
  view: View;
  title?: string;
  branch?: string;
};

export type Script = {
  title: string;
  branch: string;
  steps: readonly Step[];
  keyFrameIndex: number;
  frames: readonly Frame[];
};

const decisions = { Allow: "Allowed", Reject: "Rejected" };

const claudeRequest: Request = {
  title: "Claude Code needs permission",
  subject: "bun run test",
  replies: decisions,
};

const codexRequest: Request = {
  title: "Codex asks for approval",
  subject: "cargo test --workspace",
  replies: decisions,
};

const opencodeRequest: Request = {
  title: "OpenCode 2 needs permission",
  subject: "shell git push origin main",
  replies: decisions,
};

const reviewRequest: Request = {
  title: "A run waits for your review",
  subject: "blossom · release",
  replies: { "Review in GitHub": "Opened in your browser" },
};

const codexOther = { title: "website · Update the docs", status: "done" } as const;

const geminiOther = { title: "website · main", status: "working" } as const;

export const scripts: Readonly<Record<string, Script>> = {
  claude: {
    title: "blossom · Fix flaky tests",
    branch: "main",
    steps: [
      { label: "Read the reducer", time: "0:02" },
      { label: "Edit reducer.rs", time: "0:04" },
      { label: "Run the tests", time: "0:06" },
      { label: "Summarize the fix", time: "0:01" },
    ],
    keyFrameIndex: 2,
    frames: [
      {
        duration: 1600,
        status: "working",
        note: "One step per tool it uses.",
        view: { kind: "steps", finished: 0 },
      },
      {
        duration: 1800,
        status: "working",
        note: "Subagents are counted.",
        view: { kind: "steps", finished: 1, subagents: 2 },
      },
      {
        duration: 3600,
        status: "waiting",
        note: "Your keyboard stays where it was.",
        view: { kind: "request", request: claudeRequest },
      },
      {
        duration: 1400,
        status: "working",
        note: "Sent to Claude Code.",
        view: { kind: "answer", request: claudeRequest },
      },
      {
        duration: 1800,
        status: "working",
        note: "The turn goes on.",
        view: { kind: "steps", finished: 3 },
      },
      {
        duration: 2600,
        status: "done",
        note: "The badge turns green when the turn ends.",
        view: { kind: "steps", finished: 4 },
      },
    ],
  },
  codex: {
    title: "blossom · Add the retry policy",
    branch: "feature/retry",
    steps: [],
    keyFrameIndex: 1,
    frames: [
      {
        duration: 2400,
        status: "working",
        note: "Every session, with its status.",
        view: { kind: "sessions", other: codexOther },
      },
      {
        duration: 3600,
        status: "waiting",
        note: "Codex waits for an answer in Blossom.",
        view: { kind: "request", request: codexRequest },
      },
      {
        duration: 1400,
        status: "working",
        note: "Sent to Codex.",
        view: { kind: "answer", request: codexRequest },
      },
      {
        duration: 2600,
        status: "done",
        note: "The badge turns green when the turn ends.",
        view: { kind: "sessions", other: codexOther },
      },
    ],
  },
  gemini: {
    title: "blossom · fix/socket",
    branch: "fix/socket",
    steps: [],
    keyFrameIndex: 1,
    frames: [
      {
        duration: 2400,
        status: "working",
        note: "Confirmations are answered in Gemini CLI.",
        view: { kind: "sessions", other: geminiOther },
      },
      {
        duration: 3800,
        status: "waiting",
        note: "Confirmations are answered in Gemini CLI.",
        view: {
          kind: "waiting",
          title: "Waiting for a confirmation",
          detail: "Answer it in Gemini CLI.",
        },
      },
      {
        duration: 1800,
        status: "working",
        note: "Confirmations are answered in Gemini CLI.",
        view: { kind: "sessions", other: geminiOther },
      },
      {
        duration: 2600,
        status: "done",
        note: "Confirmations are answered in Gemini CLI.",
        view: { kind: "sessions", other: geminiOther },
      },
    ],
  },
  cursor: {
    title: "blossom · plugin/clocks",
    branch: "plugin/clocks",
    steps: [
      { label: "Reading a file", time: "0:01" },
      { label: "Editing a file", time: "0:03" },
      { label: "Running a command", time: "0:08" },
      { label: "Task", time: "0:12" },
    ],
    keyFrameIndex: 3,
    frames: [
      {
        duration: 1600,
        status: "working",
        note: "Approvals and questions stay in Cursor.",
        view: { kind: "steps", finished: 0 },
      },
      {
        duration: 1600,
        status: "working",
        note: "Approvals and questions stay in Cursor.",
        view: { kind: "steps", finished: 1 },
      },
      {
        duration: 1800,
        status: "working",
        note: "Approvals and questions stay in Cursor.",
        view: { kind: "steps", finished: 2 },
      },
      {
        duration: 2400,
        status: "working",
        note: "Approvals and questions stay in Cursor.",
        view: { kind: "steps", finished: 3, subagents: 1 },
      },
      {
        duration: 2800,
        status: "done",
        note: "Approvals and questions stay in Cursor.",
        view: { kind: "steps", finished: 4 },
      },
    ],
  },
  copilot: {
    title: "blossom · Speed up the build",
    branch: "build/cache",
    steps: [
      { label: "View turbo.json", time: "0:01" },
      { label: "Edit turbo.json", time: "0:03" },
      { label: "Build the workspaces", time: "0:14" },
      { label: "Compare the timings", time: "0:05" },
    ],
    keyFrameIndex: 2,
    frames: [
      {
        duration: 1600,
        status: "working",
        note: "Permissions are answered in Copilot CLI.",
        view: { kind: "steps", finished: 0 },
      },
      {
        duration: 1800,
        status: "working",
        note: "Permissions are answered in Copilot CLI.",
        view: { kind: "steps", finished: 1, subagents: 2 },
      },
      {
        duration: 3800,
        status: "waiting",
        note: "Permissions are answered in Copilot CLI.",
        view: {
          kind: "waiting",
          title: "Waiting for a permission",
          detail: "Answer it in Copilot CLI.",
        },
      },
      {
        duration: 1800,
        status: "working",
        note: "Permissions are answered in Copilot CLI.",
        view: { kind: "steps", finished: 3 },
      },
      {
        duration: 2600,
        status: "done",
        note: "Permissions are answered in Copilot CLI.",
        view: { kind: "steps", finished: 4 },
      },
    ],
  },
  opencode: {
    title: "blossom · release/notes",
    branch: "release/notes",
    steps: [
      { label: "Reading a file", time: "0:02" },
      { label: "Editing a file", time: "0:05" },
      { label: "Running a command", time: "0:03" },
      { label: "Editing a file", time: "0:02" },
    ],
    keyFrameIndex: 2,
    frames: [
      {
        duration: 1600,
        status: "working",
        note: "One step per tool it uses.",
        view: { kind: "steps", finished: 0 },
      },
      {
        duration: 1800,
        status: "working",
        note: "Subagents are counted.",
        view: { kind: "steps", finished: 1, subagents: 1 },
      },
      {
        duration: 3600,
        status: "waiting",
        note: "OpenCode asks too. The first answer wins.",
        view: { kind: "request", request: opencodeRequest },
      },
      {
        duration: 1400,
        status: "working",
        note: "Sent to OpenCode.",
        view: { kind: "answer", request: opencodeRequest },
      },
      {
        duration: 1800,
        status: "working",
        note: "The turn goes on.",
        view: { kind: "steps", finished: 3 },
      },
      {
        duration: 2600,
        status: "done",
        note: "The badge turns green when the turn ends.",
        view: { kind: "steps", finished: 4 },
      },
    ],
  },
  actions: {
    title: "blossom · ci",
    branch: "main",
    steps: [
      { label: "lint", time: "0:41" },
      { label: "test", time: "2:08" },
      { label: "build", time: "3:15" },
    ],
    keyFrameIndex: 5,
    frames: [
      {
        duration: 1300,
        status: "working",
        note: "The jobs of a run are its stages.",
        view: { kind: "stages", finished: 0 },
      },
      {
        duration: 1300,
        status: "working",
        note: "The jobs of a run are its stages.",
        view: { kind: "stages", finished: 1 },
      },
      {
        duration: 1300,
        status: "working",
        note: "The jobs of a run are its stages.",
        view: { kind: "stages", finished: 2 },
      },
      {
        duration: 2200,
        status: "done",
        note: "GitHub Actions is done.",
        view: { kind: "stages", finished: 3 },
      },
      {
        duration: 2600,
        status: "failed",
        note: "GitHub Actions failed at test.",
        title: "blossom · nightly",
        view: { kind: "stages", finished: 1 },
      },
      {
        duration: 3600,
        status: "waiting",
        note: "Approving happens on GitHub.",
        title: "blossom · release",
        view: { kind: "request", request: reviewRequest },
      },
      {
        duration: 2000,
        status: "waiting",
        note: "Blossom only shows the run.",
        title: "blossom · release",
        view: { kind: "answer", request: reviewRequest },
      },
    ],
  },
};
