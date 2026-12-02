import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForKiroHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "kiro";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "kiro", "socket");
const millisecondsAHookIsHeld = 75_000;
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Kiro CLI",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Kiro CLI",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForKiroHooks(tracker, socketPath, millisecondsAHookIsHeld);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`kiro adapter: cannot listen for the hooks of kiro cli. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
