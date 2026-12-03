import { Logo } from "@/components/ui/logo";
import { Notch } from "@/components/ui/notch";
import type { Adapter } from "@/lib/data/adapters";
import type { Facts } from "@/lib/data/included";
import { documentation, file } from "@/lib/links";
import { AgentTiles } from "./tiles";

type FactsPanelProps = {
  adapter: Adapter;
  facts: Facts | undefined;
  onSelect: (identifier: string) => void;
};

export function FactsPanel({ adapter, facts, onSelect }: FactsPanelProps) {
  const guide = facts === undefined ? documentation("architecture/protocol.md") : file(facts.guide);

  return (
    <Notch>
      <AgentTiles activeIdentifier={adapter.identifier} dot="opacity-0" onSelect={onSelect} />
      <div className="flex h-15 items-center gap-3 border-t border-notch-line px-4">
        <Logo
          name={adapter.name}
          logo={adapter.logo}
          colors={adapter.colors}
          className="size-9 rounded-xl"
        />
        <div className="min-w-0">
          <p className="truncate text-button-small">{adapter.name}</p>
          <a
            href={guide}
            className="text-eyebrow text-notch-ink-muted underline hover:text-notch-ink focus-visible:outline-notch-ink"
          >
            Read its guide
          </a>
        </div>
      </div>
      <dl
        tabIndex={0}
        className="flex h-54 flex-col gap-2.5 overflow-y-auto px-4 pb-3 text-eyebrow"
      >
        <div>
          <dt className="text-notch-ink-muted">Blossom shows</dt>
          <dd>{facts?.shows}</dd>
        </div>
        <div>
          <dt className="text-notch-ink-muted">Answered from the notch</dt>
          <dd>{facts?.answers}</dd>
        </div>
        <div>
          <dt className="text-notch-ink-muted">How far it was tried</dt>
          <dd>{facts?.state}</dd>
        </div>
      </dl>
    </Notch>
  );
}
