import { homedir } from "node:os";
import { join } from "node:path";
import {
  type AdapterManifest,
  ExtensionSessionTracker,
  type ExtensionTools,
  type Host,
  listenForExtensionEvents,
  processExists,
  serve,
} from "@blossom/adapter";

const agentIdentifier = "amp";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "amp", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;
const noReviewIsHeld = 0;
const noToolIsSeen: ExtensionTools = {
  commonNames: new Map(),
  files: new Map(),
  asking: new Set(),
};

const manifest: AdapterManifest = {
  displayName: "Amp",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Amp",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new ExtensionSessionTracker(host, agentIdentifier, noToolIsSeen, processExists);
  try {
    const stopListening = await listenForExtensionEvents(
      agentIdentifier,
      tracker,
      socketPath,
      noReviewIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`amp adapter: cannot listen for the plugin of amp. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
