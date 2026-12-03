import { homedir } from "node:os";
import { join } from "node:path";
import {
  type AdapterManifest,
  HookSessionTracker,
  type Host,
  listenForHookEvents,
  processExists,
  serve,
  systemClock,
} from "@blossom/adapter";
import { qwenCode } from "./agent.ts";

const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "qwen", "socket");
const millisecondsAHookIsHeld = 75_000;
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsACompletionWaitsAfterASubagent = 1_000;

const manifest: AdapterManifest = {
  displayName: "Qwen Code",
  agents: [
    {
      agentId: qwenCode.identifier,
      displayName: "Qwen Code",
      colors: { background: "#6950ef", foreground: "#ffffff" },
      logo: { catalog: "qwen" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new HookSessionTracker(
    host,
    qwenCode,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    systemClock.runAfter,
  );
  try {
    const stopListening = await listenForHookEvents(
      qwenCode.identifier,
      tracker,
      socketPath,
      millisecondsAHookIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`qwen adapter: cannot listen for the hooks of qwen code. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
