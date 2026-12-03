import { Logo } from "../_components/logo";
import { Sprite } from "../_components/sprite";
import { adapters } from "../_data/adapters";
import { plug } from "../_sprites/icons";

const cell =
  "-ml-px flex h-40 w-56 shrink-0 flex-col items-center justify-center gap-2 border border-line transition-colors hover:bg-surface-secondary md:h-50 md:w-68";

const tile = "mb-2 size-10 rounded-lg";

const kind = "font-mono text-eyebrow text-ink-faint uppercase";

function Track({ isHidden }: { isHidden: boolean }) {
  return (
    <ul
      aria-hidden={isHidden}
      className={`flex shrink-0 ${isHidden ? "motion-reduce:hidden" : ""}`}
    >
      {adapters.map((adapter) => (
        <li key={adapter.identifier} className={cell}>
          <Logo name={adapter.name} logo={adapter.logo} colors={adapter.colors} className={tile} />
          <span className="text-h5">{adapter.name}</span>
          <span className={kind}>{adapter.kind}</span>
        </li>
      ))}
      <li className={cell}>
        <span className={`grid place-items-center border border-line-strong ${tile}`}>
          <Sprite art={plug} className="w-4 text-ink-muted" />
        </span>
        <span className="text-h5">Your own</span>
        <span className={kind}>Any harness</span>
      </li>
    </ul>
  );
}

export function ToolsSection() {
  return (
    <section
      aria-label="Tools Blossom shows"
      className="overflow-hidden motion-reduce:overflow-x-auto"
    >
      <div className="flex w-max animate-parade hover:[animation-play-state:paused]">
        <Track isHidden={false} />
        <Track isHidden={true} />
      </div>
    </section>
  );
}
