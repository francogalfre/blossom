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
import { gajaeCodeTools } from "./tools.ts";

const agentIdentifier = "gjc";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "gjc", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;
const noReviewIsHeld = 0;

const manifest: AdapterManifest = {
  displayName: "Gajae-Code",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Gajae-Code",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new ExtensionSessionTracker(host, agentIdentifier, gajaeCodeTools, processExists);
  try {
    const stopListening = await listenForExtensionEvents(
      agentIdentifier,
      tracker,
      socketPath,
      noReviewIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`gjc adapter: cannot listen for the extension of gajae-code. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
