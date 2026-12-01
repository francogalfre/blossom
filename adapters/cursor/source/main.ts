import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForCursorHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "cursor";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "cursor", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Cursor CLI",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Cursor CLI",
      colors: { background: "#f2f2f0", foreground: "#000000" },
      logo: { catalog: "cursor" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForCursorHooks(tracker, socketPath);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`cursor adapter: cannot listen for the hooks of cursor. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
