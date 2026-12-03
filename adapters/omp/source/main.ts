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
import { ohMyPiTools } from "./tools.ts";

const agentIdentifier = "omp";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "omp", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsAReviewIsHeld = 15 * 60 * 1000;

const manifest: AdapterManifest = {
  displayName: "Oh My Pi",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Oh My Pi",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new ExtensionSessionTracker(host, agentIdentifier, ohMyPiTools, processExists);
  try {
    const stopListening = await listenForExtensionEvents(
      agentIdentifier,
      tracker,
      socketPath,
      millisecondsAReviewIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`omp adapter: cannot listen for the extension of oh my pi. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
