import type { Sessions } from "./acting/sessions.ts";
import type { ChangesRequest, SessionChanges } from "./protocol/changes.ts";
import type { LimitsReader } from "./protocol/limits.ts";

export interface Handlers extends Sessions {
  readLimits?: LimitsReader;
  readChanges?(request: ChangesRequest): Promise<SessionChanges | undefined>;
  stop?(): Promise<void>;
}
