import { homedir } from "node:os";
import { join } from "node:path";
import { type AdapterManifest, type Host, serve } from "@blossom/adapter";
import { listenForHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "claude";
const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "claude", "socket");
const millisecondsAHookIsHeld = 75_000;

const manifest: AdapterManifest = {
  displayName: "Claude Code",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "Claude Code",
      colors: { background: "#d97757", foreground: "#ffffff" },
      logo: { catalog: "claude" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  try {
    const stopListening = await listenForHooks(
      new SessionTracker(host, agentIdentifier),
      socketPath,
      millisecondsAHookIsHeld,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`claude adapter: cannot listen for the hooks of claude code. ${String(error)}`);
    process.exit(1);
  }
}

await serve(manifest, (host) => void track(host));
