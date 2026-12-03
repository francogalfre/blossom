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
import { codebuddyCode } from "./agent.ts";

const socketPath = join(
  homedir(),
  "Library",
  "Application Support",
  "Blossom",
  "codebuddy",
  "socket",
);
const millisecondsAHookIsHeld = 1_000;
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsACompletionWaitsAfterASubagent = 1_000;

const manifest: AdapterManifest = {
  displayName: "CodeBuddy Code",
  agents: [
    {
      agentId: codebuddyCode.identifier,
      displayName: "CodeBuddy Code",
      colors: { background: "#6c4dff", foreground: "#ffffff" },
      logo: { catalog: "codebuddy" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new HookSessionTracker(
    host,
    codebuddyCode,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    systemClock.runAfter,
  );
  try {
    const stopListening = await listenForHookEvents(
      codebuddyCode.identifier,
      tracker,
      socketPath,
      millisecondsAHookIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(
      `codebuddy adapter: cannot listen for the hooks of codebuddy code. ${String(error)}`,
    );
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
