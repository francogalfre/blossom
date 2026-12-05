"use client";

import { useEffect, useState } from "react";
import { Chip } from "@/components/notch/chip";
import { StatusIcon } from "@/components/notch/icon";
import { Keycap } from "@/components/notch/keycap";
import { Panel } from "@/components/notch/panel";
import type { Status } from "@/components/notch/status";
import { Tile } from "@/components/notch/tile";
import { adapterNamed } from "@/lib/data/adapters";
import { SmoothHeight } from "@/components/ui/smooth";

type Row = {
  agent: string;
  project: string;
  title: string;
  activity: string;
  status: Status;
  steps: readonly string[];
};

const rows: readonly Row[] = [
  {
    agent: "gemini",
    project: "blossom",
    title: "Store the settings",
    activity: "Asks which format to use",
    status: "needs",
    steps: ["Read the configuration", "Ask about the format"],
  },
  {
    agent: "claude",
    project: "blossom",
    title: "Refactor the reducer",
    activity: "Write the reducer arm",
    status: "working",
    steps: ["Read the specification", "Write the tests", "Write the reducer arm"],
  },
  {
    agent: "codex",
    project: "website",
    title: "Fix the flaky tests",
    activity: "Running the tests",
    status: "working",
    steps: ["Find the flaky test", "Run the tests"],
  },
  {
    agent: "opencode",
    project: "website",
    title: "Document the protocol",
    activity: "+84 −12 in 3 files",
    status: "done",
    steps: ["Read the protocol crate", "Write the guide"],
  },
];

const total = 240;
const stepTime = 90;

function groupsOf(grouping: "agent" | "project"): readonly { key: string; rows: readonly Row[] }[] {
  const keys = [...new Set(rows.map((row) => row[grouping]))];
  return keys.map((key) => ({ key, rows: rows.filter((row) => row[grouping] === key) }));
}

export function SessionsVisual() {
  const [grouping, setGrouping] = useState<"agent" | "project">("agent");
  const [opened, setOpened] = useState<string | undefined>(undefined);
  const [tests, setTests] = useState(118);

  useEffect(() => {
    const timer = window.setInterval(
      () => setTests((current) => (current >= total ? 0 : current + 1)),
      stepTime,
    );
    return () => window.clearInterval(timer);
  }, []);

  return (
    <div className="w-full max-w-[26rem]">
      <Panel
        label={`${rows.length} sessions`}
        aside={
          <span className="flex items-center -space-x-1.5">
            {rows.map((row) => (
              <Tile
                key={row.agent}
                agent={row.agent}
                className="size-5 rounded-tile ring-2 ring-black"
              />
            ))}
          </span>
        }
      >
        <div className="flex items-center justify-between px-4 pb-2">
          <span className="text-product-small text-white/55">Grouped by</span>
          <div
            role="radiogroup"
            aria-label="Group sessions by"
            className="flex rounded-panel bg-notch-raised p-0.5"
          >
            {(["agent", "project"] as const).map((option) => (
              <button
                key={option}
                type="button"
                role="radio"
                aria-checked={grouping === option}
                onClick={() => setGrouping(option)}
                className={`rounded-card px-2.5 py-0.5 text-product-small font-medium capitalize ${grouping === option ? "bg-white text-black" : "text-white/60 hover:text-white"}`}
              >
                {option}
              </button>
            ))}
          </div>
        </div>
        <SmoothHeight>
          <div className="flex flex-col gap-1 px-2 pb-2">
            {groupsOf(grouping).map((group) => (
              <div key={group.key} className="flex flex-col">
                <p className="flex items-center gap-2 px-2 pt-1.5 pb-1 text-product font-semibold">
                  {grouping === "agent" ? <Tile agent={group.key} /> : null}
                  {grouping === "agent" ? adapterNamed(group.key).name : group.key}
                  <span className="font-normal text-white/40">{group.rows.length}</span>
                </p>
                {group.rows.map((row) => {
                  const isOpen = opened === row.title;
                  const isCounting = row.agent === "codex";
                  const status: Status = isCounting && tests >= total ? "done" : row.status;
                  return (
                    <button
                      key={row.title}
                      type="button"
                      aria-expanded={isOpen}
                      onClick={() => setOpened(isOpen ? undefined : row.title)}
                      className="flex flex-col rounded-panel px-2 py-1.5 text-left hover:bg-white/8"
                    >
                      <span className="flex w-full items-center gap-2">
                        <StatusIcon status={status} />
                        <span className="flex min-w-0 flex-1 flex-col">
                          <span className="truncate text-product-large">{row.title}</span>
                          <span className="truncate text-product-small text-white/55">
                            {grouping === "project" ? `${adapterNamed(row.agent).name} · ` : ""}
                            {isCounting && status === "done" ? "240 passed" : row.activity}
                          </span>
                        </span>
                        {isCounting && status === "working" ? (
                          <span className="shrink-0 text-product-small tabular-nums text-white/60">
                            {tests} / {total}
                          </span>
                        ) : status === "working" ? null : (
                          <Chip status={status} />
                        )}
                      </span>
                      {isOpen ? (
                        <span className="mt-1.5 ml-5.5 flex flex-col gap-0.5 border-l border-notch-line pl-3">
                          {row.steps.map((step) => (
                            <span key={step} className="text-product-small text-white/60">
                              {step}
                            </span>
                          ))}
                        </span>
                      ) : null}
                    </button>
                  );
                })}
              </div>
            ))}
          </div>
        </SmoothHeight>
        <div className="flex items-center justify-end gap-1.5 border-t border-notch-line px-4 py-2 text-product-small text-white/45">
          <Keycap>↩</Keycap> open <Keycap>G</Keycap> group <Keycap>esc</Keycap> close
        </div>
      </Panel>
    </div>
  );
}
