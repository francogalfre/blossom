import {
  type AgentManifest,
  type Host,
  type PermissionRequest,
  type PlanEntryStatus,
  type QuestionRequest,
  type QuestionsRequest,
  type SessionTerminal,
  type StageStatus,
  serve,
} from "@blossom/adapter";
import { changesOf } from "./changes.ts";
import { MockLimits } from "./limits.ts";
import { Opening } from "./opening.ts";
import { Steering } from "./steering.ts";
import { type Turn, narrate } from "./turn.ts";

const otherAgentsDelayMilliseconds = 2_000;
const questionDelayMilliseconds = 6_000;
const answeredQuestionWorkMilliseconds = 2_000;
const permissionDelayMilliseconds = 8_000;
const secondPermissionDelayMilliseconds = 10_000;
const waitingDelayMilliseconds = 12_000;
const withdrawnPermissionDelayMilliseconds = 14_000;
const withdrawalDelayMilliseconds = 20_000;
const closingDelayMilliseconds = 24_000;
const planDelayMilliseconds = 16_000;
const editDelayMilliseconds = 18_000;
const questionsDelayMilliseconds = 26_000;
const borealisMark =
  "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4a6 6 0 0 1 0 12 6 6 0 0 1 0-12zm0 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6z";

const opening = new Opening(process.argv.slice(2));
const agents: AgentManifest[] = [
  {
    agentId: "aurora",
    displayName: "Aurora Code",
    colors: { background: "#d97757", foreground: "#ffffff" },
    logo: { catalog: "jenkins" },
    capabilities: { start: true, prompt: true, cancel: opening.declaresCancel },
    limits: "files",
    changes: true,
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

const announcedAgents = agents.slice(0, opening.agentCount);
const waitingService: AgentManifest = {
  agentId: "nimbus",
  displayName: "Nimbus CI",
  colors: { background: "#1f2328", foreground: "#ffffff" },
};
const waitingStages = ["Build", "Test", "Package", "Deploy"];
const waitingSessions = [
  { sessionId: "borealis-session", agentId: "borealis", title: "Fix the flaky notch tests" },
  { sessionId: "aurora-endpoint", agentId: "aurora", title: "Add the usage endpoint" },
  { sessionId: "aurora-session", agentId: "aurora", title: "Refactor the reducer" },
  { sessionId: "aurora-changelog", agentId: "aurora", title: "Write the changelog" },
  { sessionId: "borealis-review", agentId: "borealis", title: "Review the settings pane" },
];
const waitingProjects: Record<string, string> = {
  "aurora-endpoint": "api",
};

const testSuitePermission: PermissionRequest = {
  sessionId: "borealis-session",
  toolCall: {
    toolCallId: "borealis-tests-run",
    title: "Run the test suite",
    kind: "execute",
    content: [
      {
        type: "content",
        content: { type: "text", text: "cd apps/macos\nbun run test --filter notch" },
      },
    ],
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

const planApproval: PermissionRequest = {
  sessionId: "aurora-session",
  toolCall: {
    toolCallId: "aurora-plan",
    title: "Leave plan mode and follow this plan",
    kind: "switch_mode",
    content: [
      {
        type: "content",
        content: {
          type: "text",
          text: [
            "## Refactor the reducer",
            "",
            "1. Split `advance` by the **kind** of event.",
            "2. Move the rules of requests to `answering.rs`.",
            "3. Run `cargo test` after each step.",
            "",
            "> Nothing changes for the app.",
          ].join("\n"),
        },
      },
    ],
  },
  options: [
    { optionId: "approve", name: "Approve", kind: "allow_once" },
    { optionId: "keep", name: "Keep planning", kind: "reject_once", takesNote: true },
  ],
};

const editPermission: PermissionRequest = {
  sessionId: "borealis-session",
  toolCall: {
    toolCallId: "borealis-fix-race",
    title: "Edit apps/macos/tests/engagement.swift",
    kind: "edit",
    content: [
      {
        type: "diff",
        path: "/Users/you/blossom/apps/macos/tests/engagement.swift",
        oldText: [
          "  @Test func theArmedPanelTakesTheKeys() async throws {",
          "    let model = NotchModel.armed()",
          "    let panel = NotchPanel.test(model: model)",
          "",
          "    panel.pointerEntered()",
          "    try await Task.sleep(for: .milliseconds(50))",
          "    #expect(model.isEngaged)",
          "",
          "    panel.pointerLeft()",
          "    #expect(!model.isEngaged)",
          "  }",
        ].join("\n"),
        newText: [
          "  @Test func theArmedPanelTakesTheKeys() async throws {",
          "    let model = NotchModel.armed()",
          "    let panel = NotchPanel.test(model: model)",
          "",
          "    panel.pointerEntered()",
          "    await model.settle()",
          "    #expect(model.isEngaged)",
          "    #expect(panel.isKeyWindow)",
          "",
          "    panel.pointerLeft()",
          "    #expect(!model.isEngaged)",
          "  }",
        ].join("\n"),
      },
      {
        type: "diff",
        path: "/Users/you/blossom/apps/macos/tests/settling.swift",
        oldText: null,
        newText: "extension NotchModel {\n  func settle() async {}\n}\n",
      },
    ],
  },
  options: [
    { optionId: "allow", name: "Allow", kind: "allow_once" },
    { optionId: "reject", name: "Reject", kind: "reject_once", takesNote: true },
  ],
};

const setupQuestions: QuestionsRequest = {
  sessionId: "aurora-session",
  message: "Two things before I set up the database",
  questions: [
    {
      question: "Which database should I use?",
      options: [
        { optionId: "postgres", name: "Postgres" },
        { optionId: "sqlite", name: "SQLite" },
      ],
      takesText: true,
    },
    { question: "What should the first table be called?", options: [] },
  ],
};

const terminals: Record<string, SessionTerminal> = {
  aurora: {
    device: "/dev/ttys004",
    program: "Apple_Terminal",
    bundleIdentifier: "com.apple.Terminal",
  },
  borealis: {
    device: "/dev/ttys007",
    program: "tmux",
    bundleIdentifier: "com.googlecode.iterm2",
    itermSession: "w0t1p0:6F0E5C1A-2B3D-4E5F-8A9B-0C1D2E3F4A5B",
    tmuxSocket: "/private/tmp/tmux-501/default",
    tmuxPane: "%3",
  },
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
    { afterMilliseconds: 4_000, status: "completed" },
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
    narrate(host, auroraTurn, steering.working(auroraTurn.sessionId));
  }

  setTimeout(() => {
    for (const agent of otherAgents) {
      start(host, agent);
    }
    if (isAnnounced("borealis")) {
      host.reportActivity("borealis-session", "Running the tests", { completed: 118, total: 240 });
      narrate(host, borealisTurn, steering.working(borealisTurn.sessionId));
    }
  }, otherAgentsDelayMilliseconds);

  if (firstAgent !== undefined) {
    setTimeout(
      () => {
        void askAQuestion(host, databaseQuestion);
      },
      opening.delayOf("question", questionDelayMilliseconds),
    );

    setTimeout(() => {
      narrate(host, auroraSecondTurn, steering.working(auroraSecondTurn.sessionId));
    }, secondTurnDelayMilliseconds);

    setTimeout(
      () => {
        void ask(host, planApproval);
      },
      opening.delayOf("plan", planDelayMilliseconds),
    );

    setTimeout(
      () => {
        void askQuestions(host, setupQuestions);
      },
      opening.delayOf("questions", questionsDelayMilliseconds),
    );
  }

  if (isAnnounced("borealis")) {
    setTimeout(
      () => {
        void ask(host, editPermission);
      },
      opening.delayOf("edit", editDelayMilliseconds),
    );
  }

  setTimeout(
    () => {
      void ask(host, testSuitePermission);
    },
    opening.delayOf("command", permissionDelayMilliseconds),
  );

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

function leaveSeveralWaiting(host: Host): void {
  for (const { sessionId, agentId, title } of waitingSessions) {
    host.startSession({ sessionId, agentId });
    host.nameSession(sessionId, title, undefined, waitingProjects[sessionId] ?? "blossom");
  }
  host.startSession({ sessionId: "nimbus-site", agentId: waitingService.agentId });
  host.nameSession("nimbus-site", "Deploy", "main", "website");
  reportStages(host, ["completed", "completed", "in_progress", "pending"]);

  setTimeout(() => {
    host.updateSession("aurora-session", "completed");
    reportStages(host, ["completed", "completed", "failed", "skipped"]);
    host.updateSession("nimbus-site", "failed");
    void askAQuestion(host, { ...databaseQuestion, sessionId: "aurora-endpoint" });
    void ask(host, testSuitePermission);
  }, opening.waitingDelayMilliseconds);
}

function reportStages(host: Host, statuses: StageStatus[]): void {
  host.updateStages(
    "nimbus-site",
    waitingStages.map((name, index) => ({ name, status: statuses[index] ?? "pending" })),
  );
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
  const terminal = terminals[agent.agentId];
  if (terminal !== undefined) {
    host.placeSession?.(`${agent.agentId}-session`, terminal);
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
      host.updateSession(
        permission.sessionId,
        "failed",
        outcome.note ?? "The request was rejected",
      );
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

async function askQuestions(host: Host, request: QuestionsRequest): Promise<void> {
  const outcome = await host.askQuestions?.(request);
  if (outcome?.outcome !== "answered") {
    return;
  }

  const said = outcome.answers.map((answer) => ("text" in answer ? answer.text : answer.optionId));
  host.updateSession(request.sessionId, "working");
  host.reportActivity(request.sessionId, `Setting up ${said.join(" with ")}`);
  setTimeout(() => {
    host.updateSession(request.sessionId, "completed");
  }, answeredQuestionWorkMilliseconds);
}

const steering = new Steering();
const limits = new MockLimits(Date.now());

await serve(
  {
    displayName: "Mock",
    agents: opening.leavesSeveralWaiting ? [...announcedAgents, waitingService] : announcedAgents,
  },
  (host) => {
    steering.attach(host);
    if (opening.leavesSeveralWaiting) {
      leaveSeveralWaiting(host);
    } else {
      play(host);
    }
  },
  {
    newSession: (request) => steering.newSession(request),
    prompt: (prompt, cancellation) => steering.prompt(prompt, cancellation),
    cancelTurn: (cancellation) => steering.cancelTurn(cancellation),
    closeSession: (sessionId) => steering.closeSession(sessionId),
    readLimits: (agentId) => Promise.resolve(limits.read(agentId, Date.now())),
    readChanges: changesOf,
    stop: () => steering.stop(),
  },
);
