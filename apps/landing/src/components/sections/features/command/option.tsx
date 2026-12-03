import { motion } from "motion/react";
import { AgentIcon } from "@/components/ui/agent";
import { Keycap } from "../keycap";
import type { Item } from "./items";

type CommandOptionProps = {
  item: Item;
  index: number;
  isHeadingShown: boolean;
  isActive: boolean;
  shouldReduceMotion: boolean;
  onHighlight: () => void;
};

export function CommandOption({
  item,
  index,
  isHeadingShown,
  isActive,
  shouldReduceMotion,
  onHighlight,
}: CommandOptionProps) {
  return (
    <motion.li
      layout={!shouldReduceMotion}
      initial={{ opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.2, delay: shouldReduceMotion ? 0 : index * 0.02 }}
      role="presentation"
      className="w-full"
    >
      {isHeadingShown ? (
        <p className="px-2 pt-2 pb-1 text-eyebrow text-notch-ink-muted">{item.group}</p>
      ) : null}
      <div
        id={`command-option-${index}`}
        role="option"
        aria-selected={isActive}
        tabIndex={-1}
        onMouseEnter={onHighlight}
        className={`flex items-center gap-3 rounded-lg px-2 py-1.5 text-body-small ${isActive ? "bg-notch-raised" : ""}`}
      >
        {item.agent === null ? (
          <span
            aria-hidden="true"
            className="grid size-6 shrink-0 place-content-center rounded-md bg-notch-raised font-mono text-eyebrow-small"
          >
            {item.group.charAt(0)}
          </span>
        ) : (
          <AgentIcon identifier={item.agent} className="size-6 shrink-0 rounded-md" />
        )}
        <span className="min-w-0 flex-1 truncate">{item.label}</span>
        {isActive ? <Keycap>⏎</Keycap> : null}
      </div>
    </motion.li>
  );
}
