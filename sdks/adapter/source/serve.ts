import { Dispatcher } from "./acting/dispatcher.ts";
import { Connection } from "./connection.ts";
import type { Handlers } from "./handlers.ts";
import type { Host } from "./host.ts";
import type { AdapterManifest } from "./protocol/manifest.ts";
import { protocolVersion } from "./protocol/version.ts";
import { StdioTransport } from "./transport/stdio.ts";

const millisecondsToStop = 1_000;

export async function serve(
  manifest: AdapterManifest,
  onReady: (host: Host) => void,
  handlers: Handlers = {},
): Promise<never> {
  refuseACancelItCannotKeep(manifest, handlers);
  const report = (problem: string): void => {
    console.error(`${manifest.displayName.toLowerCase()} adapter: ${problem}`);
  };
  const transport = new StdioTransport();
  const connection = new Connection(transport);
  const dispatcher = new Dispatcher(transport, handlers, report);

  await transport.listen((message) => {
    if (message.method === "initialize" && message.id !== undefined) {
      transport.send({
        jsonrpc: "2.0",
        id: message.id,
        result: { protocolVersion, manifest },
      });
      onReady(connection);
    } else if (message.method === undefined && message.id !== undefined) {
      connection.resolve(message.id, message.result);
    } else {
      void dispatcher.receive(message);
    }
  });
  await stop(handlers, report);
  process.exit(0);
}

function refuseACancelItCannotKeep(manifest: AdapterManifest, handlers: Handlers): void {
  const cancelling = manifest.agents.filter(
    (agent) => agent.capabilities?.cancel === true || agent.capabilities?.start === true,
  );
  if (cancelling.length > 0 && handlers.cancelTurn === undefined && handlers.prompt === undefined) {
    const agentIdentifiers = cancelling.map((agent) => agent.agentId).join(", ");
    throw new Error(
      `start or cancel is declared for ${agentIdentifiers}, and the handlers have neither cancelTurn nor prompt`,
    );
  }
}

async function stop(handlers: Handlers, report: (problem: string) => void): Promise<void> {
  const stopHandler = handlers.stop?.bind(handlers);
  if (stopHandler === undefined) {
    return;
  }
  const late = Promise.withResolvers<void>();
  const timer = setTimeout(() => {
    report(`stopping took more than ${millisecondsToStop} milliseconds and was cut short`);
    late.resolve();
  }, millisecondsToStop);
  try {
    await Promise.race([stopHandler(), late.promise]);
  } catch (thrown) {
    report(`stopping failed. ${String(thrown)}`);
  } finally {
    clearTimeout(timer);
  }
}
