"use client";

import { Pause, Play, RotateCcw } from "lucide-react";
import { useInView } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { StatusIcon } from "@/components/notch/icon";
import { Panel } from "@/components/notch/panel";
import type { Status } from "@/components/notch/status";
import { Tile } from "@/components/notch/tile";
import { Switch } from "@/components/ui/switch";

const stages = ["build", "test", "lint", "deploy"];
const stageTime = 1800;
const focusLength = 25 * 60;

function clock(seconds: number): string {
  return `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}

function Pipeline() {
  const [current, setCurrent] = useState(0);
  const panel = useRef<HTMLDivElement>(null);
  const isVisible = useInView(panel, { amount: 0.5 });

  useEffect(() => {
    if (!isVisible || current >= stages.length) {
      return;
    }
    const timer = window.setTimeout(() => setCurrent((value) => value + 1), stageTime);
    return () => window.clearTimeout(timer);
  }, [current, isVisible]);

  const isDone = current >= stages.length;
  return (
    <div ref={panel} className="h-full">
      <Panel
        label="Pipelines"
        aside={
          <span className={`size-1.5 rounded-full ${isDone ? "bg-success" : "bg-white/30"}`} />
        }
        className="h-full"
      >
        <div className="flex flex-col gap-3 px-4 pb-4">
          <div className="flex items-center gap-2.5">
            <Tile agent="actions" className="size-7 rounded-card" />
            <span className="flex min-w-0 flex-1 flex-col">
              <span className="truncate text-product-large font-semibold">Release 0.2.0</span>
              <span className="truncate text-product-small text-white/55">
                galfrevn/blossom · main
              </span>
            </span>
            <span className="text-product-small tabular-nums text-white/60">
              {Math.min(current + 1, stages.length)} of {stages.length}
            </span>
          </div>
          <ul className="flex flex-col gap-1.5">
            {stages.map((stage, index) => {
              const status: Status = index < current ? "done" : "working";
              return (
                <li
                  key={stage}
                  className={`flex items-center gap-2 rounded-panel bg-notch-raised px-2.5 py-1.5 text-product ${index > current ? "opacity-40" : ""}`}
                >
                  {index > current ? (
                    <span className="size-3.5 rounded-full border-2 border-white/20" />
                  ) : (
                    <StatusIcon status={status} />
                  )}
                  {stage}
                </li>
              );
            })}
          </ul>
          <button
            type="button"
            onClick={() => setCurrent(0)}
            disabled={!isDone}
            className="flex items-center justify-center gap-1.5 rounded-panel border border-notch-line py-1.5 text-product font-medium enabled:hover:bg-white/10 disabled:opacity-40"
          >
            <RotateCcw aria-hidden="true" className="size-3.5" /> Run again
          </button>
        </div>
      </Panel>
    </div>
  );
}

function Focus() {
  const [remaining, setRemaining] = useState(focusLength);
  const [isRunning, setRunning] = useState(false);

  useEffect(() => {
    if (!isRunning) {
      return;
    }
    const timer = window.setInterval(() => setRemaining((value) => Math.max(0, value - 1)), 1000);
    return () => window.clearInterval(timer);
  }, [isRunning]);

  return (
    <Panel label="Focus · timer plugin">
      <div className="flex items-center justify-between gap-3 px-4 pb-4">
        <span className="text-display tabular-nums">{clock(remaining)}</span>
        <button
          type="button"
          onClick={() => setRunning((value) => !value)}
          aria-label={isRunning ? "Pause the timer" : "Start the timer"}
          className="grid size-9 place-items-center rounded-full bg-white text-black hover:bg-white/85"
        >
          {isRunning ? (
            <Pause aria-hidden="true" className="size-4 fill-current" />
          ) : (
            <Play aria-hidden="true" className="size-4 translate-x-px fill-current" />
          )}
        </button>
      </div>
    </Panel>
  );
}

function Sandbox() {
  const [network, setNetwork] = useState(false);
  const [files, setFiles] = useState(false);
  return (
    <Panel label="Releases · permissions">
      <div className="flex flex-col gap-2 px-4 pb-4">
        {[
          { label: "Network", isOn: network, change: setNetwork, detail: "api.github.com" },
          { label: "Files", isOn: files, change: setFiles, detail: "~/projects" },
        ].map((permission) => (
          <div key={permission.label} className="flex items-center gap-3">
            <span className="flex min-w-0 flex-1 flex-col">
              <span className="text-product-large">{permission.label}</span>
              <span className="truncate text-product-small text-white/55">
                {permission.isOn ? `Allowed: ${permission.detail}` : "Off until you allow it"}
              </span>
            </span>
            <Switch
              isOn={permission.isOn}
              label={`Allow ${permission.label.toLowerCase()} for Releases`}
              onChange={permission.change}
              tone="dark"
            />
          </div>
        ))}
      </div>
    </Panel>
  );
}

export function PluginsVisual() {
  return (
    <div className="grid w-full max-w-[40rem] grid-cols-1 gap-3 sm:grid-cols-2">
      <Pipeline />
      <div className="flex flex-col gap-3">
        <Focus />
        <Sandbox />
      </div>
    </div>
  );
}
