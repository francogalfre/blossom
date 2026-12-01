import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, serve } from "@blossom/adapter";
import { listenForHooks } from "./hook/server.ts";
import { processExists } from "./session/process.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "claude";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "claude", "socket");
const millisecondsAHookIsHeld = 75_000;
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Claude Code",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Claude Code",
      colors: { background: "#d97757", foreground: "#ffffff" },
      logo: { catalog: "claude" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForHooks(tracker, socketPath, millisecondsAHookIsHeld);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`claude adapter: cannot listen for the hooks of claude code. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
