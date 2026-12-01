import { type AgentManifest, type Host, type PermissionRequest, serve } from "@blossom/adapter";
import { type Turn, narrate } from "./turn.ts";

const otherAgentsDelayMilliseconds = 2_000;
const completionDelayMilliseconds = 4_000;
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
  },
  {
    agentId: "borealis",
    displayName: "Borealis",
    colors: { background: "#f2f2f0", foreground: "#0e0e10" },
    logo: { path: borealisMark },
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

const auroraTurn: Turn = {
  sessionId: "aurora-session",
  context: ["blossom", "macos/detail"],
  steps: ["Read the reducer", "Write the tests", "Run them"],
  beats: [
    {
      afterMilliseconds: 0,
      statuses: ["in_progress", "pending", "pending"],
      output: "reading crates/application/src/reducer.rs\n",
    },
    {
      afterMilliseconds: 1_300,
      statuses: ["completed", "in_progress", "pending"],
      output: "writing three tests in crates/application/src/turns.rs\n",
    },
    {
      afterMilliseconds: 2_600,
      statuses: ["completed", "completed", "in_progress"],
      output: `${bold}running 62 tests${plain}\n`,
    },
    { afterMilliseconds: 2_900, output: "test 20/62\r" },
    { afterMilliseconds: 3_200, output: "test 41/62\r" },
    { afterMilliseconds: 3_500, output: "test 62/62\r" },
    {
      afterMilliseconds: 3_600,
      output: `\n${green}test result: ok${plain}. 62 passed; 0 failed\n`,
    },
    { afterMilliseconds: 3_800, statuses: ["completed", "completed", "completed"] },
  ],
};

const borealisTurn: Turn = {
  sessionId: "borealis-session",
  context: ["blossom", "fix/flaky-notch"],
  steps: ["Find the flaky test", "Run it fifty times", "Fix the race"],
  beats: [
    {
      afterMilliseconds: 0,
      statuses: ["completed", "in_progress", "pending"],
      output: "the flaky test is in apps/macos/tests/engagement.swift\n",
      subagents: 2,
    },
    ...Array.from({ length: runsShown }, (_, index) => ({
      afterMilliseconds: (index + 1) * millisecondsBetweenRuns,
      output: `    run ${index + 1}/50 ${green}ok${plain}\n`,
    })),
    { afterMilliseconds: 3_500, subagents: 1 },
    { afterMilliseconds: 5_500, subagents: 0 },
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

await serve({ displayName: "Mock", agents: announcedAgents }, play);
