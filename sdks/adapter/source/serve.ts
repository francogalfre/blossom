import { Connection } from "./connection.ts";
import type { Host } from "./host.ts";
import type { AdapterManifest } from "./protocol/manifest.ts";
import { protocolVersion } from "./protocol/version.ts";
import { StdioTransport } from "./transport/stdio.ts";

export async function serve(
  manifest: AdapterManifest,
  onReady: (host: Host) => void,
): Promise<never> {
  const transport = new StdioTransport();
  const connection = new Connection(transport);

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
    }
  });
  process.exit(0);
}
