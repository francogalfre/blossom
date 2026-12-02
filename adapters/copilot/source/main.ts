import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForCopilotHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "copilot";
const socketPath = join(
  homedir(),
  "Library",
  "Application Support",
  "Blossom",
  "copilot",
  "socket",
);
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Copilot CLI",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Copilot CLI",
      colors: { background: "#f2f2f0", foreground: "#000000" },
      logo: { catalog: "copilot" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForCopilotHooks(tracker, socketPath);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`copilot adapter: cannot listen for the hooks of copilot. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
