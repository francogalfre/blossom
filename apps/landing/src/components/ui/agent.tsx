import { Logo } from "@/components/ui/logo";
import { findAdapter } from "@/lib/data/adapters";

type AgentIconProps = {
  identifier: string;
  className: string;
};

export function AgentIcon({ identifier, className }: AgentIconProps) {
  const adapter = findAdapter(identifier);

  if (adapter === undefined) {
    return null;
  }

  return (
    <Logo
      name={adapter.name}
      logo={adapter.logo}
      colors={adapter.colors}
      picture={adapter.picture}
      className={className}
    />
  );
}
