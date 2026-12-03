import { homedir, userInfo } from "node:os";
import { join } from "node:path";
import {
  type AdapterManifest,
  HookSessionTracker,
  type Host,
  listenForHookEvents,
  processExists,
  readChanges,
  serve,
} from "@blossom/adapter";
import { OwnedSessions } from "./acting/sessions.ts";
import { claudeCodeAgent } from "./hook/agent.ts";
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

const owned = new OwnedSessions({
  program: "claude",
  environment: process.env,
  patienceInMilliseconds: 25_000,
  graceInMilliseconds: 500,
  mostRunning: 4,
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
      capabilities: { start: true },
      changes: true,
    },
  ],
};

let tracker: SessionTracker | undefined;

async function track(host: Host): Promise<void> {
  const observed = new SessionTracker(
    host,
    agentIdentifier,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    runAfter,
  );
  owned.connect({
    tracker: new HookSessionTracker(
      host,
      claudeCodeAgent(host, agentIdentifier),
      () => true,
      millisecondsACompletionWaitsAfterASubagent,
      runAfter,
    ),
    isObserved: (sessionIdentifier) => observed.isTracking(sessionIdentifier),
  });
  tracker = observed;
  try {
    const stopListening = await listenForHookEvents(
      agentIdentifier,
      observed,
      socketPath,
      millisecondsAHookIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`claude adapter: cannot listen for the hooks of claude code. ${String(error)}`);
    process.exit(1);
  }
  setInterval(() => {
    observed.closeSessionsWhoseProcessIsGone();
    observed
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

await serve(manifest, (host) => void track(host), {
  readLimits: () => probe.read(),
  readChanges: ({ sessionId, since }) =>
    readChanges(tracker?.folderOf(sessionId) ?? owned.folderOf(sessionId), since),
  newSession: (request) => owned.newSession(request),
  prompt: (prompt, cancellation) => owned.prompt(prompt, cancellation),
  cancelTurn: (cancellation) => owned.cancelTurn(cancellation),
  closeSession: (sessionId) => owned.closeSession(sessionId),
  stop: () => {
    probe.stop();
    return owned.stop();
  },
});
