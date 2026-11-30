import { createInterface } from "node:readline";
import type { Message } from "../protocol/message.ts";

export class StdioTransport {
  send(message: Message): void {
    process.stdout.write(`${JSON.stringify(message)}\n`);
  }

  async listen(handler: (message: Message) => void): Promise<void> {
    for await (const line of createInterface({ input: process.stdin })) {
      handler(JSON.parse(line) as Message);
    }
  }
}
