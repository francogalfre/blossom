import type { HookEvent } from "./event.ts";
import { readHookEvent } from "./payload.ts";

const loopbackAddress = "127.0.0.1";
const hookPort = 47_821;

export function listenForHooks(onEvent: (event: HookEvent) => void): void {
  Bun.serve({
    hostname: loopbackAddress,
    port: hookPort,
    async fetch(request) {
      if (!isSentByAHook(request)) {
        return new Response(null, { status: 403 });
      }
      const body = await request.text();
      setImmediate(() => {
        const event = readHookEvent(parse(body));
        if (event !== undefined) {
          onEvent(event);
        }
      });
      return new Response();
    },
  });
}

function isSentByAHook(request: Request): boolean {
  const mediaType = request.headers.get("content-type")?.split(";")[0]?.trim().toLowerCase();
  return mediaType === "application/json" && !request.headers.has("origin");
}

function parse(body: string): unknown {
  try {
    return JSON.parse(body);
  } catch {
    console.error("claude adapter: a hook sent a body that is not json");
    return undefined;
  }
}
