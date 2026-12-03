import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForKimiHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "kimi";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "kimi", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Kimi Code",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Kimi Code",
      colors: { background: "#f2f2f0", foreground: "#000000" },
      logo: { catalog: "kimi" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForKimiHooks(tracker, socketPath);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`kimi adapter: cannot listen for the hooks of kimi. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
