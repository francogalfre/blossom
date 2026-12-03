import { homedir } from "node:os";
import { join } from "node:path";
import {
  type AdapterManifest,
  type Host,
  processExists,
  readChanges,
  serve,
} from "@blossom/adapter";
import { listenForCodexHooks } from "./hook/server.ts";
import { RolloutLimits } from "./limits/rollout.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "codex";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "codex", "socket");
const millisecondsAHookIsHeld = 75_000;
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsAFailureWaits = 65_000;
const limits = new RolloutLimits(1_048_576);

const manifest: AdapterManifest = {
  displayName: "Codex",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Codex",
      colors: { background: "#f2f2f0", foreground: "#000000" },
      logo: { catalog: "codex" },
      limits: "files",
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
    millisecondsAFailureWaits,
    runAfter,
  );
  tracker = observed;
  try {
    const stopListening = await listenForCodexHooks(
      {
        observe: (event) => {
          limits.remember(event.transcriptPath);
          observed.observe(event);
        },
        decide: (event, abandoned) => {
          limits.remember(event.transcriptPath);
          return observed.decide(event, abandoned);
        },
      },
      socketPath,
      millisecondsAHookIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`codex adapter: cannot listen for the hooks of codex. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => observed.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

function runAfter(milliseconds: number, callback: () => void): () => void {
  const timer = setTimeout(callback, milliseconds);
  return () => clearTimeout(timer);
}

await serve(manifest, (host) => void track(host), {
  readLimits: () => limits.read(),
  readChanges: ({ sessionId, since }) => readChanges(tracker?.folderOf(sessionId), since),
});
