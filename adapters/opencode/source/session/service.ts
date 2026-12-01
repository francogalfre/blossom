import type { SessionLineage } from "./lineage.ts";

export interface OpencodeService {
  describe(sessionIdentifier: string): Promise<SessionLineage | undefined>;
  replyToPermission(
    sessionIdentifier: string,
    requestIdentifier: string,
    decision: "once" | "reject",
  ): Promise<boolean>;
  replyToForm(
    sessionIdentifier: string,
    formIdentifier: string,
    answer: Record<string, string>,
  ): Promise<boolean>;
}
