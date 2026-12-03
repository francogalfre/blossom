import { homedir } from "node:os";
import { join } from "node:path";
import {
  type AdapterManifest,
  ExtensionSessionTracker,
  type Host,
  listenForExtensionEvents,
  processExists,
  serve,
} from "@blossom/adapter";
import { mimoCodeTools } from "./tools.ts";

const agentIdentifier = "mimo";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "mimo", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;
const noReviewIsHeld = 0;

const manifest: AdapterManifest = {
  displayName: "MiMoCode",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "MiMoCode",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new ExtensionSessionTracker(host, agentIdentifier, mimoCodeTools, processExists);
  try {
    const stopListening = await listenForExtensionEvents(
      agentIdentifier,
      tracker,
      socketPath,
      noReviewIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`mimo adapter: cannot listen for the plugin of mimocode. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
