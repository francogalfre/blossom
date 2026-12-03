"use client";

import { MotionConfig, useInView, useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { Scene } from "@/components/ui/scene";
import { adapters } from "@/lib/data/adapters";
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
  const index = adapters.findIndex((adapter) => adapter.identifier === identifier);
  return adapters[(index + 1) % adapters.length]?.identifier ?? identifier;
}

export function AgentsDemo() {
  const sceneReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(sceneReference, { amount: 0.4 });
  const shouldReduceMotion = useReducedMotion();
  const [isStill, setIsStill] = useState(false);
  const [isPinned, setIsPinned] = useState(false);
  const [isHeld, setIsHeld] = useState(false);
  const [playback, setPlayback] = useState(start);
  const adapter = adapters.find((candidate) => candidate.identifier === playback.identifier);
  const script = scripts[playback.identifier];
  const frameIndex = playback.frameIndex ?? (isStill ? (script?.keyFrameIndex ?? 0) : 0);
  const frame = script?.frames[frameIndex];
  const isWaitingForVisitor = isHeld && frame?.view.kind === "request";
  const isPlaying = isInView && !isStill && !isWaitingForVisitor;

  useEffect(() => setIsStill(shouldReduceMotion === true), [shouldReduceMotion]);

  useEffect(() => {
    if (!isPlaying || !script || !frame) return;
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

  if (!adapter || !script || !frame) {
    return null;
  }

  const select = (identifier: string) => {
    setIsPinned(true);
    setPlayback((current) => ({
      identifier,
      frameIndex: null,
      run: current.run + 1,
      choice: null,
    }));
  };

  const answer = (choice: string) => {
    setIsPinned(true);
    setIsHeld(false);
    setPlayback((current) => ({ ...current, frameIndex: frameIndex + 1, choice }));
  };

  return (
    <MotionConfig reducedMotion="user">
      <div className="flex flex-col gap-3">
        <div ref={sceneReference}>
          <Scene tone="violet" backdrop="arch" className="h-104 px-4 sm:h-112">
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
          </Scene>
        </div>
        <Selector
          activeIdentifier={adapter.identifier}
          progress={isPlaying && !isPinned ? (frameIndex + 1) / script.frames.length : null}
          duration={frame.duration}
          onSelect={select}
        />
      </div>
    </MotionConfig>
  );
}
