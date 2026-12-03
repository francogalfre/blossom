export type Request = {
  agent: string;
  agentName: string;
  title: string;
  detail: string;
  prompt: string;
  isCommand: boolean;
  choices: readonly [string, string];
  answers: readonly [string, string];
};

export type Position = 0 | 1;

export const requests: readonly [Request, Request] = [
  {
    agent: "claude",
    agentName: "Claude Code",
    title: "needs permission",
    detail: "To run a command in your project",
    prompt: "Run the test suite",
    isCommand: true,
    choices: ["Allow", "Reject"],
    answers: ["Allowed", "Rejected"],
  },
  {
    agent: "codex",
    agentName: "Codex",
    title: "has a question",
    detail: "Pick one to continue",
    prompt: "Which database do I use?",
    isCommand: false,
    choices: ["Postgres", "SQLite"],
    answers: ["Postgres", "SQLite"],
  },
];

export function otherPosition(position: Position): Position {
  return position === 0 ? 1 : 0;
}
