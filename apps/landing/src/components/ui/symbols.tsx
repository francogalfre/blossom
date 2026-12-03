import { logoSymbol } from "@/components/ui/logo";
import { adapters } from "@/lib/data/adapters";
import catalog from "../../../../macos/resources/logos/catalog.json";

export function LogoSymbols() {
  return (
    <svg aria-hidden="true" width="0" height="0" className="absolute">
      <defs>
        {adapters.map((adapter) => (
          <path key={adapter.logo} id={logoSymbol(adapter.logo)} d={catalog[adapter.logo]} />
        ))}
      </defs>
    </svg>
  );
}
