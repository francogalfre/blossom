import type { Sessions } from "./acting/sessions.ts";
import type { LimitsReader } from "./protocol/limits.ts";

export interface Handlers extends Sessions {
  readLimits?: LimitsReader;
  stop?(): Promise<void>;
}
