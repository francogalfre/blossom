import { Connection } from "./connection.ts";
import type { Host } from "./host.ts";
import type { LimitsReader, LimitsReading } from "./protocol/limits.ts";
import type { AdapterManifest } from "./protocol/manifest.ts";
import { protocolVersion } from "./protocol/version.ts";
import { StdioTransport } from "./transport/stdio.ts";
import { isRecord } from "./value/record.ts";

export async function serve(
  manifest: AdapterManifest,
  onReady: (host: Host) => void,
  readLimits?: LimitsReader,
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
    } else if (message.method === "limits/read" && message.id !== undefined && readLimits) {
      void answerLimits(transport, message.id, message.params, readLimits);
    } else if (message.method === undefined && message.id !== undefined) {
      connection.resolve(message.id, message.result);
    }
  });
  process.exit(0);
}

export async function answerLimits(
  transport: Pick<StdioTransport, "send">,
  identifier: number,
  params: unknown,
  readLimits: LimitsReader,
): Promise<void> {
  const agentId = isRecord(params) && typeof params.agentId === "string" ? params.agentId : "";
  const result: LimitsReading = await readLimits(agentId).catch(() => ({ status: "failed" }));
  transport.send({ jsonrpc: "2.0", id: identifier, result });
}
