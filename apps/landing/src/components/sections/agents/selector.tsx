import { motion } from "motion/react";
import { Logo } from "@/components/ui/logo";
import { Reveal } from "@/components/ui/reveal";
import { featured } from "@/lib/data/adapters";
import { MoreAgents } from "./more";

const tile =
  "relative isolate flex h-14 w-full items-center gap-2.5 overflow-hidden rounded-2xl bg-surface-secondary px-2.5 text-left text-button-small sm:gap-3 sm:px-3.5";

const pressable = "group hover:-translate-y-0.5 active:scale-97";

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
      {featured.map((adapter, index) => {
        const isActive = adapter.identifier === activeIdentifier;

        return (
          <Reveal element="li" key={adapter.identifier} delay={index * 0.035}>
            <button
              type="button"
              aria-pressed={isActive}
              onClick={() => onSelect(adapter.identifier)}
              className={`${tile} ${pressable} ${isActive ? "text-surface" : "text-ink hover:bg-line"}`}
            >
              {isActive ? (
                <motion.span
                  layoutId="agents-selected"
                  transition={{ type: "spring", stiffness: 380, damping: 32 }}
                  aria-hidden="true"
                  className="absolute inset-0 -z-10 rounded-2xl bg-surface-invert"
                />
              ) : null}
              <Logo
                name={adapter.name}
                logo={adapter.logo}
                colors={adapter.colors}
                picture={adapter.picture}
                className={icon}
              />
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
      <Reveal element="li" delay={featured.length * 0.035}>
        <MoreAgents className={`${tile} text-ink`} />
      </Reveal>
    </ul>
  );
}
