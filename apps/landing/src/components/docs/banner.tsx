import Link from "next/link";
import { Logo } from "@/components/ui/logo";
import { adapters } from "@/lib/data/adapters";

type AdapterBannerProps = {
  identifier: string;
  title: string;
  connection: string;
};

const monogramTileColors = { background: "#ffffff", foreground: "#26251e" };

export function AdapterBanner({ identifier, title, connection }: AdapterBannerProps) {
  const adapter = adapters.find((candidate) => candidate.identifier === identifier);

  return (
    <div className="not-prose mb-6 flex items-center justify-between gap-4 rounded-card border border-line-subtle bg-card px-4 py-3.5">
      <div className="flex min-w-0 items-center gap-3">
        {adapter === undefined ? (
          <Logo
            name={title}
            logo={undefined}
            colors={monogramTileColors}
            picture={identifier === "mock" ? "mock" : undefined}
            className="size-9 rounded-panel"
          />
        ) : (
          <Logo
            name={adapter.name}
            logo={adapter.logo}
            colors={adapter.colors}
            picture={adapter.picture}
            className="size-9 rounded-panel"
          />
        )}
        <div className="flex min-w-0 flex-col gap-1">
          <span className="truncate text-body font-medium text-ink">{title}</span>
          <span className="w-fit rounded-full border border-line bg-surface px-2 py-0.5 text-caption text-ink-secondary">
            {connection}
          </span>
        </div>
      </div>
      <Link
        href="/docs/adapters"
        className="shrink-0 text-small text-accent hover:text-accent-hover"
      >
        ← All adapters
      </Link>
    </div>
  );
}
