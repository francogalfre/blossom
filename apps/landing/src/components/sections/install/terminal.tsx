"use client";

import { useInView } from "motion/react";
import { useRef } from "react";
import { Reveal } from "@/components/ui/reveal";
import { commands, stepAfter } from "./commands";
import { CopyButton } from "./copy";
import { InstallGuide } from "./guide";
import { TerminalLine } from "./line";
import { ReadyNotice } from "./ready";
import { useTyping } from "./typing";

export function InstallTerminal() {
  const terminalReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(terminalReference, { once: true, margin: "0px 0px -20% 0px" });
  const { finishedLineCount, characterCount, isFinished } = useTyping(isInView);

  return (
    <div className="grid gap-6 lg:grid-cols-[2fr_3fr] lg:items-stretch">
      <InstallGuide currentStep={stepAfter(finishedLineCount)} />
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
          <div className="flex flex-1 flex-col gap-1 p-4 font-mono text-body-small sm:p-6">
            {commands.slice(0, finishedLineCount + 1).map((command, index) => {
              const isTyping = index === finishedLineCount;

              return (
                <TerminalLine
                  key={command}
                  text={isTyping ? command.slice(0, characterCount) : command}
                  isTyping={isTyping}
                />
              );
            })}
            {isFinished ? <ReadyNotice /> : null}
          </div>
        </div>
      </Reveal>
    </div>
  );
}
