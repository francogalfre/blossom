export interface AdapterManifest {
  displayName: string;
  agents: AgentManifest[];
}

export interface AgentManifest {
  agentId: string;
  displayName: string;
  colors: { background: string; foreground: string };
}
