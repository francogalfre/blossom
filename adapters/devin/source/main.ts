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
import { devinCli } from "./agent.ts";
import { dialectOfDevin } from "./dialect.ts";

const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "devin", "socket");
const millisecondsAHookIsHeld = 75_000;
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsACompletionWaitsAfterASubagent = 1_000;

const manifest: AdapterManifest = {
  displayName: "Devin CLI",
  agents: [
    {
      agentId: devinCli.identifier,
      displayName: "Devin CLI",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new HookSessionTracker(
    host,
    devinCli,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    systemClock.runAfter,
  );
  try {
    const stopListening = await listenForHookEvents(
      devinCli.identifier,
      tracker,
      socketPath,
      millisecondsAHookIsHeld,
      dialectOfDevin,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`devin adapter: cannot listen for the hooks of devin cli. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
