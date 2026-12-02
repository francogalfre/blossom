import { homedir, userInfo } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForClaudeCodeHooks } from "./hook/server.ts";
import { UsageProbe } from "./limits/probe.ts";
import { SessionTracker } from "./session/tracker.ts";
import { TranscriptReader } from "./transcript/reader.ts";

const agentIdentifier = "claude";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "claude", "socket");
const millisecondsAHookIsHeld = 75_000;
const millisecondsBetweenChecks = 5_000;
const millisecondsACompletionWaitsAfterASubagent = 1_000;
const transcripts = new TranscriptReader({
  projectsFolder: join(homedir(), ".claude", "projects"),
  userIdentifier: userInfo().uid,
  largestEndInBytes: 65_536,
  longestLookInMilliseconds: 1_000,
});

const probe = new UsageProbe({
  program: "claude",
  environment: process.env,
  patienceInMilliseconds: 25_000,
  idleInMilliseconds: 90_000,
});

const manifest: AdapterManifest = {
  displayName: "Claude Code",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Claude Code",
      colors: { background: "#d97757", foreground: "#ffffff" },
      logo: { catalog: "claude" },
      limits: "command",
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(
    host,
    agentIdentifier,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    runAfter,
  );
  try {
    const stopListening = await listenForClaudeCodeHooks(
      tracker,
      socketPath,
      millisecondsAHookIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`claude adapter: cannot listen for the hooks of claude code. ${String(error)}`);
    process.exit(1);
  }
  setInterval(() => {
    tracker.closeSessionsWhoseProcessIsGone();
    tracker
      .endTurnsTheUserInterrupted((sessionIdentifier, transcriptPath, sizeAtTheLastLook) =>
        transcripts.look(sessionIdentifier, transcriptPath, sizeAtTheLastLook),
      )
      .catch(() => console.error("claude adapter: an interrupted turn could not be ended"));
  }, millisecondsBetweenChecks);
}

function runAfter(milliseconds: number, callback: () => void): () => void {
  const timer = setTimeout(callback, milliseconds);
  return () => clearTimeout(timer);
}

await serve(manifest, (host) => void track(host), { readLimits: () => probe.read() });
