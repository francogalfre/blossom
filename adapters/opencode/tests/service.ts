import type { SessionLineage } from "../source/session/lineage.ts";
import type { OpencodeService } from "../source/session/service.ts";

export class RecordingService implements OpencodeService {
  readonly lineages = new Map<string, SessionLineage>();
  readonly described: string[] = [];
  readonly replies: string[] = [];
  isReplyAccepted = true;

  describe(sessionIdentifier: string): Promise<SessionLineage | undefined> {
    this.described.push(sessionIdentifier);
    return Promise.resolve(this.lineages.get(sessionIdentifier));
  }

  replyToPermission(
    sessionIdentifier: string,
    requestIdentifier: string,
    decision: "once" | "reject",
  ): Promise<boolean> {
    this.replies.push(`${sessionIdentifier} ${requestIdentifier} ${decision}`);
    return Promise.resolve(this.isReplyAccepted);
  }

  replyToForm(
    sessionIdentifier: string,
    formIdentifier: string,
    answer: Record<string, string>,
  ): Promise<boolean> {
    this.replies.push(`${sessionIdentifier} ${formIdentifier} ${JSON.stringify(answer)}`);
    return Promise.resolve(this.isReplyAccepted);
  }
}
