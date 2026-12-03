"use client";

import { useInView } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { Scene } from "@/components/ui/scene";
import { findAdapter } from "@/lib/data/adapters";
import type { Facts } from "@/lib/data/included";
import { usePrefersReducedMotion } from "@/lib/motion";
import { FactsPanel } from "./facts";
import { featured } from "./featured";
import { AgentsPanel } from "./panel";
import { scripts } from "./script";
import { Selector } from "./selector";

type Playback = {
  identifier: string;
  frameIndex: number | null;
  run: number;
  choice: string | null;
};

const start: Playback = { identifier: "claude", frameIndex: null, run: 0, choice: null };

function following(identifier: string): string {
  const index = featured.findIndex((adapter) => adapter.identifier === identifier);

  return featured[(index + 1) % featured.length]?.identifier ?? identifier;
}

type AgentsDemoProps = {
  facts: Readonly<Record<string, Facts>>;
};

export function AgentsDemo({ facts }: AgentsDemoProps) {
  const sceneReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(sceneReference, { amount: 0.4 });
  const isStill = usePrefersReducedMotion();
  const [isPinned, setIsPinned] = useState(false);
  const [isHeld, setIsHeld] = useState(false);
  const [playback, setPlayback] = useState(start);
  const adapter = findAdapter(playback.identifier);
  const script = scripts[playback.identifier];
  const frameIndex = playback.frameIndex ?? (isStill ? (script?.keyFrameIndex ?? 0) : 0);
  const frame = script?.frames[frameIndex];
  const isWaitingForVisitor = isHeld && frame?.view.kind === "request";
  const isPlaying = isInView && !isStill && !isWaitingForVisitor;

  useEffect(() => {
    if (!isPlaying || !script || !frame) {
      return;
    }

    const timer = setTimeout(() => {
      setPlayback((current) => {
        if (frameIndex < script.frames.length - 1) {
          return { ...current, frameIndex: frameIndex + 1 };
        }

        return {
          identifier: isPinned ? current.identifier : following(current.identifier),
          frameIndex: 0,
          run: current.run + 1,
          choice: null,
        };
      });
    }, frame.duration);

    return () => clearTimeout(timer);
  }, [isPlaying, isPinned, script, frame, frameIndex]);

  if (!adapter) {
    return null;
  }

  function select(identifier: string) {
    setIsPinned(true);
    setPlayback((current) => ({
      identifier,
      frameIndex: null,
      run: current.run + 1,
      choice: null,
    }));
  }

  function answer(choice: string) {
    setIsPinned(true);
    setIsHeld(false);
    setPlayback((current) => ({ ...current, frameIndex: frameIndex + 1, choice }));
  }

  return (
    <div className="flex flex-col gap-3">
      <div ref={sceneReference}>
        <Scene tone="rose" backdrop="arch" className="h-92 px-3 sm:h-96 sm:px-4">
          {script && frame ? (
            <AgentsPanel
              adapter={adapter}
              script={script}
              frame={frame}
              run={playback.run}
              choice={playback.choice}
              isPlaying={isPlaying}
              onSelect={select}
              onAnswer={answer}
              onHold={setIsHeld}
            />
          ) : (
            <FactsPanel adapter={adapter} facts={facts[adapter.identifier]} onSelect={select} />
          )}
        </Scene>
      </div>
      <Selector
        activeIdentifier={adapter.identifier}
        progress={isPlaying && !isPinned && script ? (frameIndex + 1) / script.frames.length : null}
        duration={frame?.duration ?? 0}
        onSelect={select}
      />
    </div>
  );
}
