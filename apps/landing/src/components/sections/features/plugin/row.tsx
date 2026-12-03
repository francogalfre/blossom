import { AnimatePresence, motion } from "motion/react";
import { PluginHosts } from "./hosts";
import type { Plugin } from "./list";

type PluginRowProps = {
  plugin: Plugin;
  isEnabled: boolean;
  revealDurationInSeconds: number;
  onToggle: () => void;
};

export function PluginRow({
  plugin,
  isEnabled,
  revealDurationInSeconds,
  onToggle,
}: PluginRowProps) {
  return (
    <li>
      <div className="flex items-center gap-3">
        <span
          aria-hidden="true"
          className="grid size-7 shrink-0 place-content-center rounded-lg bg-notch-raised font-mono text-eyebrow"
        >
          {plugin.initial}
        </span>
        <div className="min-w-0">
          <p className="text-button-small">{plugin.name}</p>
          <p className="text-eyebrow text-notch-ink-muted">{isEnabled ? plugin.grant : "Off"}</p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={isEnabled}
          aria-label={`${plugin.name} plugin`}
          onClick={onToggle}
          className={`relative ml-auto flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 after:absolute after:-inset-x-1 after:-inset-y-3 focus-visible:outline-2 focus-visible:outline-notch-ink ${isEnabled ? "justify-end bg-mint-500" : "justify-start bg-notch-raised"}`}
        >
          <motion.span
            layout
            transition={{ type: "spring", stiffness: 500, damping: 35 }}
            className="size-4 rounded-full bg-notch-ink"
          />
        </button>
      </div>
      <AnimatePresence initial={false}>
        {isEnabled && plugin.hosts.length > 0 ? (
          <PluginHosts hosts={plugin.hosts} durationInSeconds={revealDurationInSeconds} />
        ) : null}
      </AnimatePresence>
    </li>
  );
}
