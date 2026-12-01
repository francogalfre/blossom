import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, processExists, serve } from "@blossom/adapter";
import { listenForGeminiCliHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "gemini";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "gemini", "socket");
const millisecondsBetweenChecksOfProcesses = 5_000;

const manifest: AdapterManifest = {
  displayName: "Gemini CLI",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Gemini CLI",
      colors: { background: "#8e75b2", foreground: "#000000" },
      logo: { catalog: "gemini" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new SessionTracker(host, agentIdentifier, processExists);
  try {
    const stopListening = await listenForGeminiCliHooks(tracker, socketPath);
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`gemini adapter: cannot listen for the hooks of gemini cli. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
