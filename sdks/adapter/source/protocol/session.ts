export interface SessionStarted {
  sessionId: string;
  agentId: string;
  url?: string;
}

export interface SessionProgress {
  completed: number;
  total: number;
}

export type SessionStatus = "working" | "requires_action" | "completed" | "failed";

export interface Stage {
  name: string;
  status: StageStatus;
}

export type StageStatus = "pending" | "in_progress" | "completed" | "failed" | "skipped";

export interface PlanEntry {
  content: string;
  priority?: string;
  status: PlanEntryStatus;
}

export interface SessionTerminal {
  device?: string;
  processes?: number[];
  program?: string;
  bundleIdentifier?: string;
  itermSession?: string;
  tmuxSocket?: string;
  tmuxPane?: string;
  weztermSocket?: string;
  weztermPane?: string;
  kittySocket?: string;
  kittyWindow?: string;
  zellijSession?: string;
  zellijPane?: string;
  cmuxSurface?: string;
  zed?: boolean;
}

export type PlanEntryStatus = "pending" | "in_progress" | "completed" | "failed";

export type SessionChange =
  | { sessionUpdate: "status_update"; status: SessionStatus; reason?: string | undefined }
  | { sessionUpdate: "activity_update"; activity: string; progress?: SessionProgress | undefined }
  | {
      sessionUpdate: "session_info_update";
      title?: string | undefined;
      branch?: string | undefined;
      project?: string | undefined;
      terminal?: SessionTerminal | undefined;
    }
  | { sessionUpdate: "stages_update"; stages: Stage[] }
  | { sessionUpdate: "subagents_update"; running: number }
  | { sessionUpdate: "context_update"; context: string[] }
  | { sessionUpdate: "plan"; entries: PlanEntry[] }
  | { sessionUpdate: "output_update"; text: string };
