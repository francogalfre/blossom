"use client";

import { motion, useInView, useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { Flipbook } from "@/components/ui/flipbook";
import { Reveal } from "@/components/ui/reveal";
import { flower } from "@/lib/sprites/flower";
import { CopyButton } from "./copy";

const commands = [
  "git clone https://github.com/galfrevn/blossom.git",
  "cd blossom",
  "bun install && bun run bootstrap",
  "bun run dev",
];

const stepOfCommand = [0, 0, 1, 2];

const steps = [
  { title: "Clone", body: "Get the source." },
  { title: "Bootstrap", body: "Installs dependencies, the Rust toolchain and the tools." },
  { title: "Run", body: "Builds the app and opens it in your notch." },
  {
    title: "Allow the first launch",
    body: "Signed ad hoc, not notarized: allow it once under Privacy and Security.",
  },
];

const typingDelay = 32;
const lineDelay = 500;

export function InstallTerminal() {
  const [lineIndex, setLineIndex] = useState(0);
  const [characterCount, setCharacterCount] = useState(0);
  const terminalReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(terminalReference, { once: true, margin: "0px 0px -20% 0px" });
  const shouldReduceMotion = useReducedMotion();
  const finishedLineCount = shouldReduceMotion ? commands.length : lineIndex;
  const isFinished = finishedLineCount === commands.length;
  const currentStep = isFinished ? steps.length - 1 : (stepOfCommand[finishedLineCount] ?? 0);

  useEffect(() => {
    if (!isInView || isFinished) {
      return;
    }
    const isLineTyped = characterCount === commands[lineIndex]?.length;
    const timer = window.setTimeout(
      () => {
        if (isLineTyped) {
          setLineIndex(lineIndex + 1);
          setCharacterCount(0);
        } else {
          setCharacterCount(characterCount + 1);
        }
      },
      isLineTyped ? lineDelay : typingDelay,
    );
    return () => window.clearTimeout(timer);
  }, [isInView, isFinished, lineIndex, characterCount]);

  return (
    <div className="grid gap-6 lg:grid-cols-[2fr_3fr] lg:items-stretch">
      <ol className="flex flex-col gap-2">
        {steps.map((step, index) => (
          <Reveal
            element="li"
            key={step.title}
            delay={index * 0.06}
            className={`flex flex-1 items-start gap-4 rounded-2xl p-5 transition-colors duration-300 ${
              index === currentStep ? "bg-surface-secondary" : ""
            }`}
          >
            <span
              className={`flex size-7 shrink-0 items-center justify-center rounded-full text-button-small tabular-nums transition-colors duration-300 ${
                index <= currentStep
                  ? "bg-surface-invert text-surface"
                  : "bg-surface-secondary text-ink-muted"
              }`}
            >
              {index + 1}
            </span>
            <div className="flex flex-col gap-1">
              <h3 className="text-h6">{step.title}</h3>
              <p className="text-body-base text-ink-muted">{step.body}</p>
            </div>
          </Reveal>
        ))}
      </ol>
      <Reveal from="grow" delay={0.1} className="grid">
        <div
          ref={terminalReference}
          className="flex min-h-96 flex-col overflow-hidden rounded-2xl bg-notch text-notch-ink"
        >
          <div className="flex items-center gap-2 border-b border-notch-line px-4 py-3">
            <span aria-hidden="true" className="size-3 rounded-full bg-ember-500" />
            <span aria-hidden="true" className="size-3 rounded-full bg-sun-500" />
            <span aria-hidden="true" className="size-3 rounded-full bg-mint-500" />
            <span className="ml-auto">
              <CopyButton text={commands.join("\n")} />
            </span>
          </div>
          <div className="flex flex-1 flex-col gap-1 p-6 font-mono text-body-small">
            {commands.map((command, index) => {
              if (index > finishedLineCount) {
                return null;
              }
              const isTyping = index === finishedLineCount;
              return (
                <div key={command} className="flex flex-col gap-1">
                  <p className="break-all">
                    <span className="text-notch-ink-muted">$ </span>
                    {isTyping ? command.slice(0, characterCount) : command}
                    {isTyping ? (
                      <span
                        aria-hidden="true"
                        className="ml-0.5 inline-block h-4 w-2 animate-blink bg-notch-ink align-middle"
                      />
                    ) : null}
                  </p>
                  {isTyping ? null : <p className="text-notch-ink-muted">✓ done</p>}
                </div>
              );
            })}
            {isFinished ? (
              <motion.div
                initial={{ opacity: 0, scale: shouldReduceMotion ? 1 : 0.6 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ type: "spring", stiffness: 300, damping: 16 }}
                className="mt-auto flex items-center justify-center gap-3 pt-6 font-sans"
              >
                <Flipbook frames={flower} className="w-8 animate-hover" />
                <span>Blossom is in your notch.</span>
              </motion.div>
            ) : null}
          </div>
        </div>
      </Reveal>
    </div>
  );
}
