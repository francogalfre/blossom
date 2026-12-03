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
import { piTools } from "./tools.ts";

const agentIdentifier = "pi";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "pi", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;
const noReviewIsHeld = 0;

const manifest: AdapterManifest = {
  displayName: "Pi",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Pi",
      colors: { background: "#f2f2f0", foreground: "#000000" },
      logo: { catalog: "pi" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new ExtensionSessionTracker(host, agentIdentifier, piTools, processExists);
  try {
    const stopListening = await listenForExtensionEvents(
      agentIdentifier,
      tracker,
      socketPath,
      noReviewIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`pi adapter: cannot listen for the extension of pi. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
