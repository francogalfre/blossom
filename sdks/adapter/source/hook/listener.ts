import type { SessionTerminal } from "../protocol/session.ts";
import { claimSocketPath, createdForTheUserOnly, ownershipOf } from "./socket.ts";
import { terminalOf } from "./terminal.ts";

const headerOfTheProcess = "Blossom-Process";
const headerOfTheFolder = "Blossom-Folder";
const typeOfAForm = "application/x-www-form-urlencoded";
const positiveInteger = /^[1-9]\d*$/;
const longestFolder = 1024;
const invisibleCharacter = /\p{C}/u;

export interface HookReceiver<Event> {
  readonly adapterName: string;
  read(
    body: unknown,
    processIdentifier: number | undefined,
    terminal: SessionTerminal | undefined,
    folder: string | undefined,
  ): Event | undefined;
  awaitsADecision(event: Event): boolean;
  observe(event: Event): void;
  decide(event: Event, abandoned: AbortSignal): Promise<object | undefined>;
}

export async function listenForHooks<Event>(
  receiver: HookReceiver<Event>,
  socketPath: string,
  millisecondsAHookIsHeld: number,
): Promise<() => void> {
  const report = (problem: string): void => {
    console.error(`${receiver.adapterName} adapter: ${problem}`);
  };
  await claimSocketPath(socketPath);
  const server = createdForTheUserOnly(socketPath, () =>
    Bun.serve({
      unix: socketPath,
      async fetch(request) {
        const event = receiver.read(
          bodyOf(request.headers.get("Content-Type"), await request.text(), report),
          processIdentifierOf(request),
          terminalOf(request.headers),
          folderOf(request),
        );
        if (event === undefined) {
          return new Response();
        }
        if (!receiver.awaitsADecision(event)) {
          setImmediate(() => {
            try {
              receiver.observe(event);
            } catch (error) {
              report(`a hook could not be handled. ${String(error)}`);
            }
          });
          return new Response();
        }
        const abandoned = AbortSignal.any([
          request.signal,
          AbortSignal.timeout(millisecondsAHookIsHeld),
        ]);
        const decision = await receiver.decide(event, abandoned);
        return decision === undefined ? new Response() : Response.json(decision);
      },
      error(error) {
        report(`a hook could not be handled. ${String(error)}`);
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

function processIdentifierOf(request: Request): number | undefined {
  const text = request.headers.get(headerOfTheProcess);
  if (text === null || !positiveInteger.test(text)) {
    return undefined;
  }
  const processIdentifier = Number(text);
  return Number.isSafeInteger(processIdentifier) ? processIdentifier : undefined;
}

function bodyOf(type: string | null, body: string, report: (problem: string) => void): unknown {
  return type === typeOfAForm ? Object.fromEntries(new URLSearchParams(body)) : parse(body, report);
}

function folderOf(request: Request): string | undefined {
  const folder = request.headers.get(headerOfTheFolder)?.trim();
  return folder !== undefined &&
    folder.startsWith("/") &&
    folder.length <= longestFolder &&
    !invisibleCharacter.test(folder)
    ? folder
    : undefined;
}

function parse(body: string, report: (problem: string) => void): unknown {
  try {
    return JSON.parse(body);
  } catch {
    report("a hook sent a body that is not json");
    return undefined;
  }
}
