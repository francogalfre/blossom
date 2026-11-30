import { type AgentManifest, type Host, type PermissionRequest, serve } from "@blossom/adapter";

const completionDelayMilliseconds = 4_000;
const permissionDelayMilliseconds = 8_000;
const secondPermissionDelayMilliseconds = 10_000;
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
    { optionId: "allow", name: "Allow", kind: "allow_once" },
    { optionId: "allow-always", name: "Always", kind: "allow_always" },
    { optionId: "reject", name: "Reject", kind: "reject_once" },
    { optionId: "reject-always", name: "Never", kind: "reject_always" },
  ],
};

function play(host: Host): void {
  for (const agent of announcedAgents) {
    host.startSession({ sessionId: `${agent.agentId}-session`, agentId: agent.agentId });
  }

  setTimeout(() => {
    host.updateSession("aurora-session", "completed");
  }, completionDelayMilliseconds);

  setTimeout(() => {
    void ask(host, testSuitePermission);
  }, permissionDelayMilliseconds);

  if (announcedAgents.some((agent) => agent.agentId === "cirrus")) {
    setTimeout(() => {
      void ask(host, previewDeploymentPermission);
    }, secondPermissionDelayMilliseconds);
  }
}

async function ask(host: Host, permission: PermissionRequest): Promise<void> {
  const outcome = await host.requestPermission(permission);
  if (outcome.outcome !== "selected") {
    return;
  }

  const selected = permission.options.find((option) => option.optionId === outcome.optionId);
  if (selected !== undefined) {
    const isAllowed = selected.kind === "allow_once" || selected.kind === "allow_always";
    host.updateSession(permission.sessionId, isAllowed ? "completed" : "failed");
  }
}

await serve({ displayName: "Mock", agents: announcedAgents }, play);
