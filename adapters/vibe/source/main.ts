import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForVibeHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "vibe";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "vibe", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Mistral Vibe",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Mistral Vibe",
      colors: { background: "#fa520f", foreground: "#000000" },
      logo: { catalog: "mistral" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForVibeHooks(tracker, socketPath);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`vibe adapter: cannot listen for the hooks of vibe. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
