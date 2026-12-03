import { motion } from "motion/react";
import { Logo } from "@/components/ui/logo";
import { Reveal } from "@/components/ui/reveal";
import { adapters } from "@/lib/data/adapters";
import { documentation } from "@/lib/links";

const tile =
  "group relative isolate flex h-14 w-full items-center gap-2.5 overflow-hidden rounded-2xl bg-surface-secondary px-2.5 text-left text-button-small hover:-translate-y-0.5 active:scale-97 sm:gap-3 sm:px-3.5";

const icon = "size-7 rounded-lg transition-transform duration-300 group-hover:scale-110";

type SelectorProps = {
  activeIdentifier: string;
  progress: number | null;
  duration: number;
  onSelect: (identifier: string) => void;
};

export function Selector({ activeIdentifier, progress, duration, onSelect }: SelectorProps) {
  return (
    <ul className="grid grid-cols-2 gap-2 sm:gap-3 md:grid-cols-4">
      {adapters.map((adapter, index) => {
        const isActive = adapter.identifier === activeIdentifier;

        return (
          <Reveal element="li" key={adapter.identifier} delay={index * 0.035}>
            <button
              type="button"
              aria-pressed={isActive}
              onClick={() => onSelect(adapter.identifier)}
              className={`${tile} ${isActive ? "text-surface" : "text-ink hover:bg-line"}`}
            >
              {isActive ? (
                <motion.span
                  layoutId="agents-selected"
                  transition={{ type: "spring", stiffness: 380, damping: 32 }}
                  aria-hidden="true"
                  className="absolute inset-0 -z-10 rounded-2xl bg-surface-invert"
                />
              ) : null}
              <Logo name={adapter.logo} colors={adapter.colors} className={icon} />
              <span className="min-w-0 leading-tight">{adapter.name}</span>
              {isActive && progress !== null ? (
                <motion.span
                  key={adapter.identifier}
                  initial={{ scaleX: 0 }}
                  animate={{ scaleX: progress }}
                  transition={{ duration: duration / 1000, ease: "linear" }}
                  aria-hidden="true"
                  className="absolute inset-x-0 bottom-0 h-0.5 origin-left bg-bloom-500"
                />
              ) : null}
            </button>
          </Reveal>
        );
      })}
      <Reveal element="li" delay={adapters.length * 0.035}>
        <a
          href={documentation("architecture/protocol.md")}
          className={`${tile} text-ink hover:bg-line`}
        >
          <span
            aria-hidden="true"
            className={`grid shrink-0 place-items-center bg-bloom-500 text-white ${icon}`}
          >
            +
          </span>
          <span className="min-w-0 leading-tight">Your own harness</span>
        </a>
      </Reveal>
    </ul>
  );
}
