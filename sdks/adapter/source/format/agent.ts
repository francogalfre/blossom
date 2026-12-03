import type { HookDecision } from "./decision.ts";
import type { HookEvent } from "./event.ts";
import type { PendingRequests } from "./pending.ts";
import type { AgentTools } from "./tools.ts";

export interface HookAgent {
  identifier: string;
  tools: AgentTools;
  questionTools?: ReadonlySet<string>;
  requestIn?(event: HookEvent): AskedRequest | undefined;
}

export type AskedRequest = (
  requests: PendingRequests,
  abandoned: AbortSignal,
) => Promise<HookDecision | undefined>;
