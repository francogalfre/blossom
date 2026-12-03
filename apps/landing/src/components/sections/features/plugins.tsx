"use client";

import { AnimatePresence, motion } from "motion/react";
import { useState } from "react";
import { Notch } from "@/components/ui/notch";
import { usePrefersReducedMotion } from "@/lib/motion";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";
import { plugins } from "./plugin/list";
import { PluginRow } from "./plugin/row";

const revealDurationInSeconds = 0.25;

export function PluginsDemo() {
  const [enabledNames, setEnabledNames] = useState<readonly string[]>(["Releases", "Focus"]);
  const prefersReducedMotion = usePrefersReducedMotion();

  function toggle(name: string) {
    setEnabledNames((current) =>
      current.includes(name)
        ? current.filter((candidate) => candidate !== name)
        : [...current, name],
    );
  }

  const indicators = (
    <span className="flex items-center gap-1" aria-hidden="true">
      <AnimatePresence>
        {enabledNames.map((name) => (
          <motion.span
            key={name}
            initial={{ opacity: 0, scale: 0 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0 }}
            className="size-1.5 rounded-full bg-mint-500"
          />
        ))}
      </AnimatePresence>
    </span>
  );

  return (
    <Notch>
      <NotchHeader label="Plugins" trailing={indicators} />
      <ul className="flex flex-col gap-4 px-4 pt-2 pb-5 sm:px-5">
        {plugins.map((plugin) => (
          <PluginRow
            key={plugin.name}
            plugin={plugin}
            isEnabled={enabledNames.includes(plugin.name)}
            revealDurationInSeconds={prefersReducedMotion ? 0 : revealDurationInSeconds}
            onToggle={() => toggle(plugin.name)}
          />
        ))}
      </ul>
      <NotchFooter>
        <span>Network stays off until you allow it.</span>
      </NotchFooter>
    </Notch>
  );
}
