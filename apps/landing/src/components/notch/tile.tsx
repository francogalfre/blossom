import { Logo } from "@/components/ui/logo";
import { adapterNamed } from "@/lib/data/adapters";

type TileProps = {
  agent: string;
  className?: string;
};

export function Tile({ agent, className = "size-5 rounded-tile" }: TileProps) {
  const adapter = adapterNamed(agent);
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
