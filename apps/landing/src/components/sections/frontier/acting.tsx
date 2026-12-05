"use client";

import { Check } from "lucide-react";
import { useState } from "react";
import { Tile } from "@/components/notch/tile";
import { Switch } from "@/components/ui/switch";
import { SmoothHeight } from "@/components/ui/smooth";

export function ActingVisual() {
  const [isAllowed, setAllowed] = useState(false);
  const [isStarted, setStarted] = useState(false);

  return (
    <div className="flex w-full flex-col gap-2">
      <div className="flex items-center gap-3 rounded-window bg-surface px-3 py-2.5 shadow-window">
        <Tile agent="claude" className="size-6 rounded-tile" />
        <span className="flex-1 text-product text-ink">Let Blossom act on Claude Code</span>
        <Switch
          isOn={isAllowed}
          label="Let Blossom act on Claude Code"
          onChange={(value) => {
            setAllowed(value);
            setStarted(false);
          }}
        />
      </div>
      <div
        className={`flex flex-col gap-2 rounded-window bg-surface p-3 shadow-window transition-opacity ${isAllowed ? "" : "opacity-50"}`}
      >
        <p className="text-product-small text-ink-tertiary">New session</p>
        <p className="text-product-large text-ink">Fix the flaky notch tests</p>
        <p className="flex justify-between text-product-small">
          <span className="text-ink-tertiary">Works in</span>
          <span className="font-mono text-ink">blossom/fix-flaky-tests</span>
        </p>
        <SmoothHeight>
          {isStarted ? (
            <p className="flex items-center gap-1.5 rounded-panel bg-added-surface px-2.5 py-1.5 text-product text-added">
              <Check aria-hidden="true" className="size-3.5" strokeWidth={2.5} />
              Started in a new worktree
            </p>
          ) : (
            <button
              type="button"
              disabled={!isAllowed}
              onClick={() => setStarted(true)}
              className="w-full rounded-panel bg-ink py-1.5 text-product font-medium text-surface enabled:hover:bg-ink-hover disabled:cursor-not-allowed"
            >
              {isAllowed ? "Start  ⌘↩" : "Turn acting on first"}
            </button>
          )}
        </SmoothHeight>
      </div>
    </div>
  );
}
