import { type AgentManifest, type Host, serve } from "@blossom/adapter";

const completionDelayMilliseconds = 4_000;
const permissionDelayMilliseconds = 8_000;
const defaultAgentCount = 2;

const agents: AgentManifest[] = [
  {
    agentId: "aurora",
    displayName: "Aurora Code",
    colors: { background: "#d97757", foreground: "#ffffff" },
  },
  {
    agentId: "borealis",
    displayName: "Borealis",
    colors: { background: "#10a37f", foreground: "#ffffff" },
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

function play(host: Host): void {
  for (const agent of announcedAgents) {
    host.startSession({ sessionId: `${agent.agentId}-session`, agentId: agent.agentId });
  }

  setTimeout(() => {
    host.updateSession("aurora-session", "completed");
  }, completionDelayMilliseconds);

  setTimeout(() => {
    void askToRunTheTestSuite(host);
  }, permissionDelayMilliseconds);
}

async function askToRunTheTestSuite(host: Host): Promise<void> {
  const outcome = await host.requestPermission({
    sessionId: "borealis-session",
    toolCall: {
      toolCallId: "borealis-tests-run",
      title: "Run the test suite",
    },
    options: [
      { optionId: "allow", name: "Allow", kind: "allow_once" },
      { optionId: "reject", name: "Reject", kind: "reject_once" },
    ],
  });
  if (outcome.outcome !== "selected") {
    return;
  }

  if (outcome.optionId === "allow") {
    host.updateSession("borealis-session", "completed");
  } else if (outcome.optionId === "reject") {
    host.updateSession("borealis-session", "failed");
  }
}

await serve({ displayName: "Mock", agents: announcedAgents }, play);
