import { type AgentManifest, type Host, type StageStatus, serve } from "@blossom/adapter";

const stageMilliseconds = 3_000;
const pauseBetweenRunsMilliseconds = 6_000;
const defaultFailingStage = 3;
const stageNames = ["Build", "Test", "Package", "Deploy"];
const runName = "CI";

const service: AgentManifest = {
  agentId: "nimbus",
  displayName: "Nimbus CI",
  colors: { background: "#1f2328", foreground: "#ffffff" },
};

const namedStage = Number(process.argv[2]);
const failingStage =
  Number.isInteger(namedStage) && namedStage >= 1 && namedStage <= stageNames.length
    ? namedStage
    : defaultFailingStage;

async function play(host: Host): Promise<void> {
  await run(host, "nimbus-main", "main");
  await Bun.sleep(pauseBetweenRunsMilliseconds);
  await run(host, "nimbus-pull", "feature/stages", failingStage);
}

async function run(
  host: Host,
  sessionId: string,
  branch: string,
  failingAt?: number,
): Promise<void> {
  const statuses: StageStatus[] = stageNames.map(() => "pending");
  const report = (): void => {
    host.updateStages(
      sessionId,
      stageNames.map((name, index) => ({ name, status: statuses[index] ?? "pending" })),
    );
  };

  host.startSession({
    sessionId,
    agentId: service.agentId,
    url: `https://example.com/nimbus/${sessionId}`,
  });
  host.nameSession(sessionId, runName, branch);
  report();
  for (const index of stageNames.keys()) {
    statuses[index] = "in_progress";
    report();
    await Bun.sleep(stageMilliseconds);
    if (index + 1 === failingAt) {
      statuses[index] = "failed";
      statuses.fill("skipped", index + 1);
      report();
      host.updateSession(sessionId, "failed");
      return;
    }
    statuses[index] = "completed";
  }
  report();
  host.updateSession(sessionId, "completed");
}

await serve({ displayName: "Mock pipeline", agents: [service] }, (host) => {
  void play(host);
});
