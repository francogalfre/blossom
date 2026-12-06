"use client";

import { useState } from "react";
import { Tile } from "@/components/notch/tile";
import { Switch } from "@/components/ui/switch";
import { adapterNamed } from "@/lib/data/adapters";

const found = [
  { agent: "claude", file: "~/.claude/settings.json" },
  { agent: "codex", file: "~/.codex/hooks.json" },
  { agent: "gemini", file: "~/.gemini/settings.json" },
  { agent: "opencode", file: "its own service, nothing installed" },
  { agent: "pi", file: "~/.pi/agent/extensions/blossom.ts" },
] as const;

export function ConnectVisual() {
  const [connected, setConnected] = useState<ReadonlySet<string>>(new Set(["claude", "opencode"]));

  function toggle(agent: string, isOn: boolean) {
    setConnected((current) => {
      const next = new Set(current);
      if (isOn) {
        next.add(agent);
      } else {
        next.delete(agent);
      }
      return next;
    });
  }

  return (
    <div className="w-full max-w-[22rem] overflow-hidden rounded-window bg-surface shadow-window">
      <div className="flex items-center justify-between border-b border-line-subtle px-4 py-2.5">
        <span className="text-product-large text-ink">Agents on this Mac</span>
        <span className="text-product-small tabular-nums text-ink-tertiary">
          {connected.size} of {found.length} connected
        </span>
      </div>
      <ul className="divide-y divide-line-subtle">
        {found.map((entry) => {
          const isOn = connected.has(entry.agent);
          const name = adapterNamed(entry.agent).name;
          return (
            <li key={entry.agent} className="flex items-center gap-3 px-4 py-2.5">
              <Tile agent={entry.agent} className="size-7 rounded-card" />
              <span className="flex min-w-0 flex-1 flex-col">
                <span className="text-product-large text-ink">{name}</span>
                <span
                  className={`truncate font-mono text-product-small transition-colors ${isOn ? "text-ink-secondary" : "text-ink-tertiary"}`}
                >
                  {isOn ? entry.file : "Not connected"}
                </span>
              </span>
              <Switch
                isOn={isOn}
                label={`Connect ${name}`}
                onChange={(value) => toggle(entry.agent, value)}
              />
            </li>
          );
        })}
      </ul>
    </div>
  );
}
