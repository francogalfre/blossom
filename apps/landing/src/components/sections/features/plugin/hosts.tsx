import { motion } from "motion/react";

type PluginHostsProps = {
  hosts: readonly string[];
  durationInSeconds: number;
};

export function PluginHosts({ hosts, durationInSeconds }: PluginHostsProps) {
  return (
    <motion.div
      initial={{ height: 0, opacity: 0 }}
      animate={{ height: "auto", opacity: 1 }}
      exit={{ height: 0, opacity: 0 }}
      transition={{ duration: durationInSeconds }}
      className="ml-10 overflow-hidden"
    >
      <ul className="mt-2 rounded-lg bg-notch-raised px-3 py-1.5">
        {hosts.map((host) => (
          <li
            key={host}
            className="truncate py-0.5 font-mono text-eyebrow-small text-notch-ink-muted"
          >
            {host}
          </li>
        ))}
      </ul>
    </motion.div>
  );
}
