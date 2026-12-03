export type FileChange = "modified" | "added" | "deleted";

export interface ChangedFile {
  name: string;
  change: FileChange;
  added?: number;
  removed?: number;
}

export interface SessionChanges {
  files: ChangedFile[];
  unlisted: number;
  added: number;
  removed: number;
  commits?: number;
}

export interface ChangesRequest {
  sessionId: string;
  since?: number;
}
