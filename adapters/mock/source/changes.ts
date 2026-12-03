import type { ChangesRequest, SessionChanges } from "@blossom/adapter";

const changes: SessionChanges = {
  files: [
    { name: "reducer.rs", change: "modified", added: 48, removed: 12 },
    { name: "peek.rs", change: "modified", added: 31, removed: 19 },
    { name: "projects.rs", change: "added", added: 17, removed: 0 },
  ],
  unlisted: 0,
  added: 96,
  removed: 31,
};

export function changesOf(request: ChangesRequest): Promise<SessionChanges | undefined> {
  return Promise.resolve(request.sessionId.startsWith("aurora-") ? changes : undefined);
}
