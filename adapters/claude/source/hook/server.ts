import type { HookDecision } from "./decision.ts";
import type { HookEvent } from "./event.ts";
import { readHookEvent } from "./payload.ts";
import { claimSocketPath, createdForTheUserOnly, ownershipOf } from "./socket.ts";

interface HookListener {
  observe(event: HookEvent): void;
  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined>;
}

export async function listenForHooks(
  listener: HookListener,
  socketPath: string,
  millisecondsAHookIsHeld: number,
): Promise<() => void> {
  await claimSocketPath(socketPath);
  const server = createdForTheUserOnly(socketPath, () =>
    Bun.serve({
      unix: socketPath,
      async fetch(request) {
        const event = readHookEvent(parse(await request.text()));
        if (event === undefined) {
          return new Response();
        }
        if (event.name !== "PermissionRequest") {
          setImmediate(() => {
            try {
              listener.observe(event);
            } catch (error) {
              report(error);
            }
          });
          return new Response();
        }
        const abandoned = AbortSignal.any([
          request.signal,
          AbortSignal.timeout(millisecondsAHookIsHeld),
        ]);
        const decision = await listener.decide(event, abandoned);
        return decision === undefined ? new Response() : Response.json(decision);
      },
      error(error) {
        report(error);
        return new Response();
      },
    }),
  );
  const stillOwnsTheSocket = ownershipOf(socketPath);
  return () => {
    if (stillOwnsTheSocket()) {
      void server.stop(true);
    }
  };
}

function report(error: unknown): void {
  console.error(`claude adapter: a hook could not be handled. ${String(error)}`);
}

function parse(body: string): unknown {
  try {
    return JSON.parse(body);
  } catch {
    console.error("claude adapter: a hook sent a body that is not json");
    return undefined;
  }
}
