"use client";

import { Check, Undo2 } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useState } from "react";
import { Chip } from "@/components/notch/chip";
import { Keycap } from "@/components/notch/keycap";
import { Panel } from "@/components/notch/panel";
import { Tile } from "@/components/notch/tile";
import { adapterNamed } from "@/lib/data/adapters";
import { SmoothHeight } from "@/components/ui/smooth";

type Example = {
  kind: "Edit" | "Command" | "Plan" | "Question";
  agent: string;
  title: string;
  lines: readonly { tone: "plain" | "added" | "removed"; text: string }[];
  answers: readonly [string, string];
};

const examples: readonly Example[] = [
  {
    kind: "Edit",
    agent: "claude",
    title: "Edit panel/request.rs",
    lines: [
      { tone: "plain", text: "pub fn panel(of request: &Request) -> Panel {" },
      { tone: "removed", text: "    Panel::peek()" },
      { tone: "added", text: "    Panel::request(request.content())" },
      { tone: "added", text: "        .without_the_keyboard()" },
      { tone: "plain", text: "}" },
    ],
    answers: ["Allow", "Reject"],
  },
  {
    kind: "Command",
    agent: "codex",
    title: "Run the test suite",
    lines: [
      { tone: "plain", text: "cd apps/macos" },
      { tone: "plain", text: "bun run test --filter notch" },
    ],
    answers: ["Allow", "Reject"],
  },
  {
    kind: "Plan",
    agent: "claude",
    title: "Split the reducer in three",
    lines: [
      { tone: "plain", text: "1. Move the toasts to their own reducer" },
      { tone: "plain", text: "2. Keep the attention order in the core" },
      { tone: "plain", text: "3. Test each arm on its own" },
    ],
    answers: ["Approve", "Send back"],
  },
  {
    kind: "Question",
    agent: "gemini",
    title: "Which format should the settings use?",
    lines: [],
    answers: ["TOML", "JSON"],
  },
];

const tones = {
  plain: "text-white/80",
  added: "bg-success/12 text-success",
  removed: "bg-failure/12 text-failure",
};

const answerDelay = 1600;

export function RequestsVisual() {
  const [index, setIndex] = useState(0);
  const [answer, setAnswer] = useState<string | undefined>(undefined);
  const [isHovered, setHovered] = useState(false);
  const example = examples[index] ?? examples[0];

  useEffect(() => {
    if (answer === undefined) {
      return;
    }
    const timer = window.setTimeout(() => {
      setAnswer(undefined);
      setIndex((current) => (current + 1) % examples.length);
    }, answerDelay);
    return () => window.clearTimeout(timer);
  }, [answer]);

  useEffect(() => {
    if (!isHovered || example === undefined || answer !== undefined) {
      return;
    }
    const keys = example.kind === "Question" ? ["1", "2"] : ["a", "d"];
    function press(event: KeyboardEvent) {
      const position = keys.indexOf(event.key.toLowerCase());
      if (position >= 0 && example !== undefined) {
        event.preventDefault();
        setAnswer(example.answers[position]);
      }
    }
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, [isHovered, example, answer]);

  if (example === undefined) {
    return null;
  }
  const name = adapterNamed(example.agent).name;
  const keys = example.kind === "Question" ? ["1", "2"] : ["A", "D"];
  const isPositive = answer === example.answers[0];

  return (
    <div className="flex w-full max-w-[28rem] flex-col items-center gap-4">
      <div
        role="tablist"
        aria-label="Kinds of request"
        className="flex gap-1 rounded-full bg-surface/60 p-1 backdrop-blur"
      >
        {examples.map((candidate, position) => (
          <button
            key={candidate.kind}
            type="button"
            role="tab"
            aria-selected={position === index}
            onClick={() => {
              setAnswer(undefined);
              setIndex(position);
            }}
            className={`rounded-full px-3 py-1 text-caption font-medium ${position === index ? "bg-ink text-surface" : "text-ink-secondary hover:text-ink"}`}
          >
            {candidate.kind}
          </button>
        ))}
      </div>
      <div
        className="w-full"
        onPointerEnter={() => setHovered(true)}
        onPointerLeave={() => setHovered(false)}
      >
        <Panel
          label="Request 1 of 1"
          aside={<span className="size-1.5 rounded-full bg-attention" />}
        >
          <SmoothHeight>
            <AnimatePresence mode="wait" initial={false}>
              <motion.div
                key={`${index} ${answer ?? ""}`}
                initial={{ opacity: 0, y: 4 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -4 }}
                transition={{ duration: 0.16 }}
                className="flex flex-col gap-3 px-4 pb-4"
              >
                <div className="flex items-center gap-2.5">
                  <Tile agent={example.agent} className="size-8 rounded-panel" />
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span className="truncate text-product-large font-semibold">
                      {name} {example.kind === "Question" ? "asks you" : "needs you"}
                    </span>
                    <span className="truncate text-product-small text-white/55">
                      {example.title}
                    </span>
                  </span>
                  {answer === undefined ? <Chip status="needs" /> : null}
                </div>
                {answer === undefined ? (
                  <>
                    {example.lines.length > 0 ? (
                      <div className="overflow-hidden rounded-panel border border-notch-line bg-notch-raised py-1.5 font-mono text-product-small">
                        {example.lines.map((line) => (
                          <p
                            key={line.text}
                            className={`truncate px-3 whitespace-pre ${tones[line.tone]}`}
                          >
                            {line.text}
                          </p>
                        ))}
                      </div>
                    ) : null}
                    <div className="grid grid-cols-2 gap-2">
                      {example.answers.map((label, position) => (
                        <button
                          key={label}
                          type="button"
                          onClick={() => setAnswer(label)}
                          className={`flex items-center justify-center gap-2 rounded-panel py-2 text-product font-semibold ${
                            position === 0 && example.kind !== "Question"
                              ? "bg-white text-black hover:bg-white/85"
                              : "border border-notch-line bg-notch-raised text-white hover:bg-white/10"
                          }`}
                        >
                          {label} <Keycap>{keys[position]}</Keycap>
                        </button>
                      ))}
                    </div>
                  </>
                ) : (
                  <p className="flex items-center gap-2 rounded-panel border border-notch-line bg-notch-raised px-3 py-3 text-product">
                    {isPositive || example.kind === "Question" ? (
                      <Check aria-hidden="true" className="size-4 text-success" strokeWidth={2.5} />
                    ) : (
                      <Undo2 aria-hidden="true" className="size-4 text-attention" />
                    )}
                    <span>
                      {answer}. {name} goes on, and your editor never lost the keyboard.
                    </span>
                  </p>
                )}
              </motion.div>
            </AnimatePresence>
          </SmoothHeight>
        </Panel>
      </div>
      <p className="text-caption text-ink-secondary">
        {isHovered ? "Keys answer now" : "Rest the pointer on the panel, then use the keys"}
      </p>
    </div>
  );
}
