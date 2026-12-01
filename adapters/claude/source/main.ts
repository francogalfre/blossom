import { type AdapterManifest, type Host, serve } from "@blossom/adapter";
import { listenForHooks } from "./hook/server.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "claude";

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

function track(host: Host): void {
  const tracker = new SessionTracker(host, agentIdentifier);
  try {
    listenForHooks((event) => {
      tracker.observe(event);
    });
  } catch (error) {
    console.error(`claude adapter: cannot listen for the hooks of claude code. ${String(error)}`);
    process.exit(1);
  }
}

await serve(manifest, track);
