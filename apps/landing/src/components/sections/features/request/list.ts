export type Change = {
  sign: "+" | "−";
  text: string;
};

export type Request = {
  agent: string;
  agentName: string;
  title: string;
  detail: string;
  prompt: string;
  isCommand: boolean;
  changes?: readonly Change[];
  choices: readonly [string, string];
  answers: readonly [string, string];
};

export type Position = 0 | 1;

export const requests: readonly [Request, Request] = [
  {
    agent: "claude",
    agentName: "Claude Code",
    title: "needs permission",
    detail: "To edit a file of your project",
    prompt: "reducer.rs",
    isCommand: false,
    changes: [
      { sign: "−", text: "let count = 0;" },
      { sign: "+", text: "let count = sessions.len();" },
      { sign: "+", text: "badge.update(count);" },
    ],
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
