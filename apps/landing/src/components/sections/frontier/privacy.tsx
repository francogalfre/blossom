"use client";

import { Lock } from "lucide-react";
import { useState } from "react";
import { Switch } from "@/components/ui/switch";

const nothing = ["Telemetry", "Analytics", "Crash reports"];

export function PrivacyVisual() {
  const [checksUpdates, setChecksUpdates] = useState(false);
  return (
    <div className="w-full overflow-hidden rounded-window bg-surface shadow-window">
      <p className="flex items-center justify-between border-b border-line-subtle px-3 py-2 text-product text-ink">
        What leaves your Mac
        <Lock aria-hidden="true" className="size-3.5 text-ink-tertiary" />
      </p>
      <ul className="divide-y divide-line-subtle">
        {nothing.map((item) => (
          <li key={item} className="flex items-center justify-between px-3 py-2 text-product">
            <span className="text-ink">{item}</span>
            <span className="text-ink-tertiary">None, nothing to turn off</span>
          </li>
        ))}
        <li className="flex items-center justify-between gap-3 px-3 py-2 text-product">
          <span className="flex flex-col">
            <span className="text-ink">Check for updates</span>
            <span className="text-product-small text-ink-tertiary">
              {checksUpdates ? "Once a day, to GitHub" : "Only when you ask"}
            </span>
          </span>
          <Switch
            isOn={checksUpdates}
            label="Check for updates once a day"
            onChange={setChecksUpdates}
          />
        </li>
      </ul>
    </div>
  );
}
