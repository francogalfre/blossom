import { type AdapterManifest, type Host, serve } from "@blossom/adapter";
import { OpencodeSessions } from "./acting/sessions.ts";
import { registrationPathOf } from "./service/registration.ts";
import { watchService } from "./service/watch.ts";
import { SessionTracker } from "./session/tracker.ts";

const agentIdentifier = "opencode";
const millisecondsBetweenAttempts = 2_000;
const sessions = new OpencodeSessions();

const manifest: AdapterManifest = {
  displayName: "OpenCode",
  agents: [
    {
      agentId: agentIdentifier,
      displayName: "OpenCode",
      colors: { background: "#f2f2f0", foreground: "#000000" },
      logo: { catalog: "opencode" },
      capabilities: { start: true, prompt: true, cancel: true },
    },
  ],
};

function watch(host: Host): void {
  void watchService(
    {
      registrationPath: registrationPathOf(process.env),
      millisecondsBetweenAttempts,
      track: (client) => new SessionTracker(host, agentIdentifier, client),
      sessions,
      report: (problem) => {
        console.error(`opencode adapter: ${problem}`);
      },
    },
    new AbortController().signal,
  );
}

await serve(manifest, watch, sessions);
