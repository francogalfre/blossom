import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForGrokHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "grok";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "grok", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Grok Build",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Grok Build",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForGrokHooks(tracker, socketPath);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`grok adapter: cannot listen for the hooks of grok. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
