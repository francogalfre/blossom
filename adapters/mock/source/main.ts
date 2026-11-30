import { type Host, serve } from "@blossom/adapter";

const completionDelayMilliseconds = 4_000;
const permissionDelayMilliseconds = 8_000;

function play(host: Host): void {
  host.startSession({ sessionId: "aurora-refactor", agentId: "aurora" });
  host.startSession({ sessionId: "borealis-tests", agentId: "borealis" });

  setTimeout(() => {
    host.updateSession("aurora-refactor", "completed");
  }, completionDelayMilliseconds);

  setTimeout(() => {
    void host.requestPermission({
      sessionId: "borealis-tests",
      toolCall: {
        toolCallId: "borealis-tests-run",
        title: "Run the test suite",
      },
      options: [
        { optionId: "allow", name: "Allow", kind: "allow_once" },
        { optionId: "reject", name: "Reject", kind: "reject_once" },
      ],
    });
  }, permissionDelayMilliseconds);
}

await serve(
  {
    displayName: "Mock",
    agents: [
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
    ],
  },
  play,
);
