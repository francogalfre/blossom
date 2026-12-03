import { Logo } from "@/components/ui/logo";
import { adapters } from "@/lib/data/adapters";

export function AgentIcon({ identifier, className }: { identifier: string; className: string }) {
  const adapter = adapters.find((candidate) => candidate.identifier === identifier);
  if (!adapter) return null;
  return <Logo name={adapter.logo} colors={adapter.colors} className={className} />;
}
