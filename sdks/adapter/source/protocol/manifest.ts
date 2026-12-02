import type { LimitsSource } from "./limits.ts";

export interface AdapterManifest {
  displayName: string;
  agents: AgentManifest[];
}

export interface AgentManifest {
  agentId: string;
  displayName: string;
  colors: { background: string; foreground: string };
  logo?: Logo;
  limits?: LimitsSource;
}

export type Logo = { catalog: string; path?: never } | { path: string; catalog?: never };
