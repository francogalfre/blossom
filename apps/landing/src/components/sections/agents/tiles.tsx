import { motion } from "motion/react";
import { Logo } from "@/components/ui/logo";
import { adapters } from "@/lib/data/adapters";
import { spring } from "./spring";

type AgentTilesProps = {
  activeIdentifier: string;
  dot: string;
  onSelect: (identifier: string) => void;
};

const pageSize = 7;

function pageAround(identifier: string) {
  const index = adapters.findIndex((adapter) => adapter.identifier === identifier);
  const start = Math.min(index - (index % pageSize), adapters.length - pageSize);

  return adapters.slice(start, start + pageSize);
}

export function AgentTiles({ activeIdentifier, dot, onSelect }: AgentTilesProps) {
  return (
    <ul className="flex justify-between px-3 pt-4 pb-3 sm:px-4">
      {pageAround(activeIdentifier).map((candidate, index) => {
        const isActive = candidate.identifier === activeIdentifier;

        return (
          <motion.li
            key={candidate.identifier}
            initial={{ opacity: 0, scale: 0 }}
            whileInView={{ opacity: 1, scale: 1 }}
            viewport={{ once: true }}
            transition={{ ...spring, delay: index * 0.07 }}
            className="relative"
          >
            <button
              type="button"
              aria-label={`Show ${candidate.name}`}
              aria-pressed={isActive}
              onClick={() => onSelect(candidate.identifier)}
              className={`relative block rounded-lg p-0.5 after:absolute after:-inset-x-0.5 after:-inset-y-1.5 hover:-translate-y-0.5 hover:opacity-100 focus-visible:outline-notch-ink ${isActive ? "opacity-100" : "opacity-50"}`}
            >
              <Logo
                name={candidate.name}
                logo={candidate.logo}
                colors={candidate.colors}
                className="size-6 rounded-md sm:size-7"
              />
            </button>
            {isActive ? (
              <>
                <motion.span
                  layoutId="agents-tile"
                  transition={spring}
                  aria-hidden="true"
                  className="pointer-events-none absolute inset-0 rounded-lg border border-notch-ink"
                />
                <span
                  aria-hidden="true"
                  className={`absolute -top-0.5 -right-0.5 size-2 rounded-full transition duration-300 ${dot}`}
                />
              </>
            ) : null}
          </motion.li>
        );
      })}
    </ul>
  );
}
