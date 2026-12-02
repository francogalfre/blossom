import { Dispatcher } from "./acting/dispatcher.ts";
import type { Sessions } from "./acting/sessions.ts";
import { Connection } from "./connection.ts";
import type { Host } from "./host.ts";
import type { AdapterManifest } from "./protocol/manifest.ts";
import { protocolVersion } from "./protocol/version.ts";
import { StdioTransport } from "./transport/stdio.ts";

export async function serve(
  manifest: AdapterManifest,
  onReady: (host: Host) => void,
  sessions: Sessions = {},
): Promise<never> {
  const transport = new StdioTransport();
  const connection = new Connection(transport);
  const dispatcher = new Dispatcher(transport, sessions);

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
  process.exit(0);
}
