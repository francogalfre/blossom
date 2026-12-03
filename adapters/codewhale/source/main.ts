import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForCodewhaleHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "codewhale";
const socketPath = join(
  homedir(),
  "Library",
  "Application Support",
  "Blossom",
  "codewhale",
  "socket",
);
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Codewhale",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Codewhale",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForCodewhaleHooks(tracker, socketPath);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`codewhale adapter: cannot listen for the hooks of codewhale. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
