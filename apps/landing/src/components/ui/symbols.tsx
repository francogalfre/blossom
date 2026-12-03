import { logoSymbol } from "@/components/ui/logo";
import { adapters } from "@/lib/data/adapters";
import catalog from "../../../../macos/resources/logos/catalog.json";

const logos = [...new Set(adapters.flatMap((adapter) => adapter.logo ?? []))];

export function LogoSymbols() {
  return (
    <svg aria-hidden="true" width="0" height="0" className="absolute">
      <defs>
        {logos.map((logo) => (
          <path key={logo} id={logoSymbol(logo)} d={catalog[logo]} />
        ))}
      </defs>
    </svg>
  );
}
