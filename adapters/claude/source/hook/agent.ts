import type { HookAgent, Host } from "@blossom/adapter";
import { requestAskedIn, toolsThatAsk } from "../request/asked.ts";
import { toolsOfClaudeCode } from "./tools.ts";

export function claudeCodeAgent(host: Host, agentIdentifier: string): HookAgent {
  return {
    identifier: agentIdentifier,
    tools: toolsOfClaudeCode,
    questionTools: toolsThatAsk,
    requestIn: (event) => requestAskedIn(host, event),
  };
}
