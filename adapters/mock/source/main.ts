import {
  type AgentManifest,
  type Host,
  type PermissionRequest,
  type PlanEntryStatus,
  type QuestionRequest,
  serve,
} from "@blossom/adapter";
import { MockLimits } from "./limits.ts";
import { Steering } from "./steering.ts";
import { type Turn, narrate } from "./turn.ts";

const otherAgentsDelayMilliseconds = 2_000;
const completionDelayMilliseconds = 4_000;
const questionDelayMilliseconds = 6_000;
const answeredQuestionWorkMilliseconds = 2_000;
const permissionDelayMilliseconds = 8_000;
const secondPermissionDelayMilliseconds = 10_000;
const waitingDelayMilliseconds = 12_000;
const withdrawnPermissionDelayMilliseconds = 14_000;
const withdrawalDelayMilliseconds = 20_000;
const closingDelayMilliseconds = 24_000;
const defaultAgentCount = 2;
const borealisMark =
  "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4a6 6 0 0 1 0 12 6 6 0 0 1 0-12zm0 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6z";

const agents: AgentManifest[] = [
  {
    agentId: "aurora",
    displayName: "Aurora Code",
    colors: { background: "#d97757", foreground: "#ffffff" },
    logo: { catalog: "jenkins" },
    capabilities: { start: true, prompt: true, cancel: true },
    limits: "files",
  },
  {
    agentId: "borealis",
    displayName: "Borealis",
    colors: { background: "#f2f2f0", foreground: "#0e0e10" },
    logo: { path: borealisMark },
    capabilities: { prompt: true },
    limits: "command",
  },
  {
    agentId: "cirrus",
    displayName: "Cirrus",
    colors: { background: "#4285f4", foreground: "#ffffff" },
  },
  {
    agentId: "dorado",
    displayName: "Dorado",
    colors: { background: "#f5c518", foreground: "#000000" },
  },
  {
    agentId: "equinox",
    displayName: "Equinox",
    colors: { background: "#7c3aed", foreground: "#ffffff" },
  },
];

const announcedAgents = agents.slice(0, Number(process.argv[2] ?? defaultAgentCount));

const testSuitePermission: PermissionRequest = {
  sessionId: "borealis-session",
  toolCall: {
    toolCallId: "borealis-tests-run",
    title: "Run the test suite",
  },
  options: [
    { optionId: "allow", name: "Allow", kind: "allow_once" },
    { optionId: "reject", name: "Reject", kind: "reject_once" },
  ],
};

const previewDeploymentPermission: PermissionRequest = {
  sessionId: "cirrus-session",
  toolCall: {
    toolCallId: "cirrus-preview-deploy",
    title: "git push origin release/preview && bun run deploy --environment preview",
  },
  options: [
    { optionId: "allow", name: "Allow once", kind: "allow_once" },
    { optionId: "allow-always", name: "Always allow", kind: "allow_always" },
    { optionId: "reject", name: "Reject", kind: "reject_once" },
    { optionId: "reject-always", name: "Always reject", kind: "reject_always" },
  ],
};

const databaseQuestion: QuestionRequest = {
  sessionId: "aurora-session",
  question: "Which database should I use?",
  options: [
    { optionId: "postgres", name: "Postgres" },
    { optionId: "sqlite", name: "SQLite" },
    { optionId: "files", name: "Keep the JSON files" },
  ],
};

const migrationPermission: PermissionRequest = {
  sessionId: "equinox-session",
  toolCall: {
    toolCallId: "equinox-migration-run",
    title: "bun run migrate --database staging",
  },
  options: [
    { optionId: "allow", name: "Allow", kind: "allow_once" },
    { optionId: "reject", name: "Reject", kind: "reject_once" },
  ],
};

const escape = String.fromCharCode(0x1b);
const bold = `${escape}[1m`;
const green = `${escape}[32m`;
const plain = `${escape}[0m`;
const millisecondsBetweenRuns = 400;
const runsShown = 14;

const auroraSteps = [
  "Read the reducer",
  "Read the specification",
  "Write the tests",
  "Write the reducer arm",
  "Run the tests",
  "Format",
  "Lint",
];
const generatedLineCount = 6_000;
const secondTurnDelayMilliseconds = 10_000;

const auroraTurn: Turn = {
  sessionId: "aurora-session",
  context: ["blossom", "macos/detail", " ", "main", "~/projects", "never drawn"],
  beats: [
    {
      afterMilliseconds: 0,
      plan: planOf(auroraSteps, 0, { skip: 1 }),
      output: "reading crates/application/src/reducer.rs\n",
      subagents: 1,
    },
    { afterMilliseconds: 700, plan: planOf(auroraSteps, 1) },
    {
      afterMilliseconds: 1_300,
      plan: planOf(auroraSteps, 2),
      output: "writing three tests in crates/application/src/turns.rs\n",
    },
    { afterMilliseconds: 2_000, plan: planOf(auroraSteps, 3) },
    {
      afterMilliseconds: 2_600,
      plan: planOf(auroraSteps, 4),
      output: `${bold}running 62 tests${plain}\n`,
    },
    { afterMilliseconds: 2_900, output: "test 20/62\r" },
    { afterMilliseconds: 3_200, output: "test 41/62\r" },
    { afterMilliseconds: 3_500, output: "test 62/62\r" },
    {
      afterMilliseconds: 3_600,
      output: `\n${green}test result: ok${plain}. 62 passed; 0 failed\n`,
    },
    { afterMilliseconds: 3_700, plan: planOf(auroraSteps, 5) },
    { afterMilliseconds: 3_850, plan: planOf(auroraSteps, 6) },
    {
      afterMilliseconds: 3_950,
      plan: auroraSteps.map((step, index) => [step, index === 6 ? "failed" : "completed"]),
      output: "lint: one warning\n",
    },
  ],
};

const auroraSecondTurn: Turn = {
  sessionId: "aurora-session",
  beats: [
    {
      afterMilliseconds: 0,
      status: "working",
      plan: [["Read the review", "in_progress"]],
      output: Array.from(
        { length: generatedLineCount },
        (_, index) => `generated line ${index + 1}\n`,
      ).join(""),
    },
    {
      afterMilliseconds: 1_000,
      plan: [
        ["Read the review", "completed"],
        ["Answer it", "in_progress"],
      ],
      output: "the review asks for one more test\n",
      subagents: 0,
    },
    {
      afterMilliseconds: 2_900,
      plan: [
        ["Read the review", "completed"],
        ["Answer it", "completed"],
      ],
    },
    { afterMilliseconds: 3_000, status: "completed" },
  ],
};

const borealisTurn: Turn = {
  sessionId: "borealis-session",
  context: ["blossom", "fix/flaky-notch"],
  beats: [
    {
      afterMilliseconds: 0,
      plan: [
        ["Find the flaky test", "completed"],
        ["Run it fifty times", "in_progress"],
        ["Fix the race", "pending"],
      ],
      output: "the flaky test is in apps/macos/tests/engagement.swift\n",
      subagents: 2,
    },
    ...Array.from({ length: runsShown }, (_, index) => ({
      afterMilliseconds: (index + 1) * millisecondsBetweenRuns,
      output: `    run ${index + 1}/50 ${green}ok${plain}\n`,
    })),
    { afterMilliseconds: 3_500, subagents: 1 },
    { afterMilliseconds: 5_500, subagents: 0 },
    {
      afterMilliseconds: 5_900,
      plan: [
        ["Find the flaky test", "completed"],
        ["Run it fifty times", "completed"],
        ["Fix the race", "in_progress"],
      ],
    },
  ],
};

const sessionTitles: Record<string, string> = {
  aurora: "Refactor the reducer",
  borealis: "Fix the flaky notch tests",
  cirrus: "Ship the preview",
  dorado: "Review the pricing page",
  equinox: "Migrate the staging database",
};

function play(host: Host): void {
  const [firstAgent, ...otherAgents] = announcedAgents;
  if (firstAgent !== undefined) {
    start(host, firstAgent);
    host.reportActivity("aurora-session", "Reading the reducer");
    narrate(host, auroraTurn);
  }

  setTimeout(() => {
    for (const agent of otherAgents) {
      start(host, agent);
    }
    if (isAnnounced("borealis")) {
      host.reportActivity("borealis-session", "Running the tests", { completed: 118, total: 240 });
      narrate(host, borealisTurn);
    }
  }, otherAgentsDelayMilliseconds);

  setTimeout(() => {
    host.updateSession("aurora-session", "completed");
  }, completionDelayMilliseconds);

  if (firstAgent !== undefined) {
    setTimeout(() => {
      void askAQuestion(host, databaseQuestion);
    }, questionDelayMilliseconds);

    setTimeout(() => {
      narrate(host, auroraSecondTurn);
    }, secondTurnDelayMilliseconds);
  }

  setTimeout(() => {
    void ask(host, testSuitePermission);
  }, permissionDelayMilliseconds);

  if (isAnnounced("cirrus")) {
    setTimeout(() => {
      void ask(host, previewDeploymentPermission);
    }, secondPermissionDelayMilliseconds);
  }

  if (isAnnounced("dorado")) {
    setTimeout(() => {
      host.updateSession("dorado-session", "requires_action", "Which plan is the default?");
    }, waitingDelayMilliseconds);
  }

  if (isAnnounced("equinox")) {
    const answeredInTheTerminal = new AbortController();

    setTimeout(() => {
      void ask(host, migrationPermission, answeredInTheTerminal.signal);
    }, withdrawnPermissionDelayMilliseconds);

    setTimeout(() => {
      answeredInTheTerminal.abort();
    }, withdrawalDelayMilliseconds);

    setTimeout(() => {
      host.closeSession("equinox-session");
    }, closingDelayMilliseconds);
  }
}

function planOf(
  steps: string[],
  working: number,
  { skip }: { skip?: number } = {},
): [string, PlanEntryStatus][] {
  return steps
    .filter((_, index) => index !== skip)
    .map((step) => {
      const position = steps.indexOf(step);
      const status: PlanEntryStatus =
        position < working ? "completed" : position === working ? "in_progress" : "pending";
      return [step, status];
    });
}

function start(host: Host, agent: AgentManifest): void {
  host.startSession({ sessionId: `${agent.agentId}-session`, agentId: agent.agentId });
  const title = sessionTitles[agent.agentId];
  if (title !== undefined) {
    host.nameSession(`${agent.agentId}-session`, title);
  }
}

function isAnnounced(agentId: string): boolean {
  return announcedAgents.some((agent) => agent.agentId === agentId);
}

async function ask(
  host: Host,
  permission: PermissionRequest,
  withdrawal?: AbortSignal,
): Promise<void> {
  const outcome = await host.requestPermission(permission, withdrawal);
  if (outcome.outcome !== "selected") {
    return;
  }

  const selected = permission.options.find((option) => option.optionId === outcome.optionId);
  if (selected !== undefined) {
    const isAllowed = selected.kind === "allow_once" || selected.kind === "allow_always";
    if (isAllowed) {
      host.updateSession(permission.sessionId, "completed");
    } else {
      host.updateSession(permission.sessionId, "failed", "The request was rejected");
    }
  }
}

async function askAQuestion(host: Host, question: QuestionRequest): Promise<void> {
  const outcome = await host.askQuestion(question);
  if (outcome.outcome !== "selected") {
    return;
  }

  const chosen = question.options.find((option) => option.optionId === outcome.optionId);
  if (chosen !== undefined) {
    host.updateSession(question.sessionId, "working");
    host.reportActivity(question.sessionId, `Setting up ${chosen.name}`);
    setTimeout(() => {
      host.updateSession(question.sessionId, "completed");
    }, answeredQuestionWorkMilliseconds);
  }
}

const steering = new Steering();
const limits = new MockLimits(Date.now());

await serve(
  { displayName: "Mock", agents: announcedAgents },
  (host) => {
    steering.attach(host);
    play(host);
  },
  {
    newSession: (request) => steering.newSession(request),
    prompt: (prompt, cancellation) => steering.prompt(prompt, cancellation),
    closeSession: (sessionId) => steering.closeSession(sessionId),
    readLimits: (agentId) => Promise.resolve(limits.read(agentId, Date.now())),
  },
);
