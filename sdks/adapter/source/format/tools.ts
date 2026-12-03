export interface AgentTools {
  shell: ReadonlySet<string>;
  edit: ReadonlySet<string>;
  write: ReadonlySet<string>;
  files: ReadonlyMap<string, FileTool>;
  described: ReadonlyMap<string, string>;
  plain: ReadonlyMap<string, string>;
}

export interface FileTool {
  verb: string;
  field: string;
  withoutAName: string;
}
