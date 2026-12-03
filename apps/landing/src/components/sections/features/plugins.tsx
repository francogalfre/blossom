"use client";

import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useState } from "react";
import { Notch } from "@/components/ui/notch";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";

type Plugin = {
  name: string;
  initial: string;
  hosts: readonly string[];
  grant: string;
};

const plugins: readonly Plugin[] = [
  { name: "Releases", initial: "R", hosts: ["api.github.com"], grant: "Network, to these hosts" },
  {
    name: "Status",
    initial: "S",
    hosts: ["status.claude.com", "status.openai.com", "www.githubstatus.com"],
    grant: "Network, to these hosts",
  },
  { name: "Tally", initial: "T", hosts: [], grant: "Asks for nothing" },
];

export function PluginsDemo() {
  const [enabledNames, setEnabledNames] = useState<readonly string[]>(["Releases"]);
  const shouldReduceMotion = useReducedMotion();

  const toggle = (name: string) =>
    setEnabledNames((current) =>
      current.includes(name)
        ? current.filter((candidate) => candidate !== name)
        : [...current, name],
    );

  const indicators = (
    <span className="flex items-center gap-1" aria-hidden="true">
      <AnimatePresence>
        {enabledNames.map((name) => (
          <motion.span
            key={name}
            initial={{ opacity: 0, scale: shouldReduceMotion ? 1 : 0 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: shouldReduceMotion ? 1 : 0 }}
            className="size-1.5 rounded-full bg-mint-500"
          />
        ))}
      </AnimatePresence>
    </span>
  );

  return (
    <Notch>
      <NotchHeader label="Plugins" trailing={indicators} />
      <ul className="flex flex-col gap-4 px-5 pt-2 pb-5">
        {plugins.map((plugin) => {
          const isOn = enabledNames.includes(plugin.name);
          return (
            <li key={plugin.name}>
              <div className="flex items-center gap-3">
                <span
                  aria-hidden="true"
                  className="grid size-7 shrink-0 place-content-center rounded-lg bg-notch-raised font-mono text-eyebrow"
                >
                  {plugin.initial}
                </span>
                <div className="min-w-0">
                  <p className="text-button-small">{plugin.name}</p>
                  <p className="text-eyebrow text-notch-ink-muted">{isOn ? plugin.grant : "Off"}</p>
                </div>
                <button
                  type="button"
                  role="switch"
                  aria-checked={isOn}
                  aria-label={`${plugin.name} plugin`}
                  onClick={() => toggle(plugin.name)}
                  className={`ml-auto flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 focus-visible:outline-2 focus-visible:outline-notch-ink ${isOn ? "justify-end bg-mint-500" : "justify-start bg-notch-raised"}`}
                >
                  <motion.span
                    layout
                    transition={{ type: "spring", stiffness: 500, damping: 35 }}
                    className="size-4 rounded-full bg-notch-ink"
                  />
                </button>
              </div>
              <AnimatePresence initial={false}>
                {isOn && plugin.hosts.length > 0 ? (
                  <motion.ul
                    initial={{ height: 0, opacity: 0 }}
                    animate={{ height: "auto", opacity: 1 }}
                    exit={{ height: 0, opacity: 0 }}
                    transition={{ duration: shouldReduceMotion ? 0 : 0.25 }}
                    className="ml-10 overflow-hidden"
                  >
                    <li className="mt-2 rounded-lg bg-notch-raised px-3 py-1.5">
                      <ul>
                        {plugin.hosts.map((host) => (
                          <li
                            key={host}
                            className="truncate py-0.5 font-mono text-eyebrow-small text-notch-ink-muted"
                          >
                            {host}
                          </li>
                        ))}
                      </ul>
                    </li>
                  </motion.ul>
                ) : null}
              </AnimatePresence>
            </li>
          );
        })}
      </ul>
      <NotchFooter>
        <span>Network stays off until you allow it.</span>
      </NotchFooter>
    </Notch>
  );
}
