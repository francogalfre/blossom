import { Logo } from "@/components/ui/logo";
import { featured } from "@/lib/data/adapters";
import { checkIncludedAdapters } from "@/lib/data/included";

checkIncludedAdapters();

export function LogosSection() {
  return (
    <section id="logos" className="bg-surface px-5 pt-0 pb-10">
      <div className="mx-auto w-full max-w-site text-center">
        <h2 className="mb-6 text-small text-ink">
          Works every day with the AI coding agents you already run
        </h2>
        <ul className="grid grid-cols-2 gap-2.5 sm:grid-cols-4 lg:grid-cols-8">
          {featured.map((adapter) => (
            <li
              key={adapter.identifier}
              className="flex h-16 items-center justify-center gap-2 rounded-card border border-line-subtle bg-card px-3 sm:h-18 md:h-[100px]"
            >
              <Logo
                name={adapter.name}
                logo={adapter.logo}
                colors={adapter.colors}
                picture={adapter.picture}
                className="size-6 rounded-panel"
              />
              <span className="truncate text-small text-ink">{adapter.name}</span>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
