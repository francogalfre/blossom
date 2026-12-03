"use client";

import { type CSSProperties, useEffect, useRef, useState } from "react";
import { Flipbook } from "../../_components/flipbook";
import { Sprite } from "../../_components/sprite";
import { claw } from "../../_sprites/claw";
import { crate } from "../../_sprites/crate";
import { factory } from "../../_sprites/factory";
import { hook } from "../../_sprites/hook";
import { laptop } from "../../_sprites/laptop";
import { pot } from "../../_sprites/pot";
import { robot } from "../../_sprites/robot";
import { smoke } from "../../_sprites/smoke";
import { type Block, blocks, lastPlacement, scenes, type Tone } from "../_data/scenes";

const sceneDuration = 2600;
const hookSpan = 92;

const tones: Record<Tone, string> = {
  light: "bg-bloom-300",
  medium: "bg-bloom-400",
  strong: "bg-bloom-500",
  deep: "bg-bloom-700",
};

const shapes: Record<Block["shape"], string> = {
  square: "size-full",
  diamond: "size-full rotate-45 scale-70",
  half: "absolute bottom-0 size-1/2",
};

const sides: Record<Block["side"], string> = {
  left: "left-0 translate-x-[calc(var(--column)*var(--cell))]",
  right: "right-0 -translate-x-[calc(var(--column)*var(--cell))]",
};

const slide = "transition-[translate] duration-700 ease-out";

function position(column: number, row: number): CSSProperties {
  return { "--column": column, "--row": row } as CSSProperties;
}

export function HeroAnimation() {
  const [sceneIndex, setSceneIndex] = useState(0);
  const stage = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const element = stage.current;
    if (element === null || window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }
    let timer: number | undefined;
    const observer = new IntersectionObserver(([entry]) => {
      window.clearInterval(timer);
      if (entry?.isIntersecting === true) {
        timer = window.setInterval(
          () => setSceneIndex((index) => (index + 1) % scenes.length),
          sceneDuration,
        );
      }
    });
    observer.observe(element);
    return () => {
      observer.disconnect();
      window.clearInterval(timer);
    };
  }, []);

  const scene = scenes[sceneIndex];
  if (scene === undefined) {
    return null;
  }
  const stepColumn = scene.placements.step?.column ?? 1;

  return (
    <div ref={stage} aria-hidden="true" className="@container absolute inset-0 overflow-hidden">
      <span className="absolute -top-174 -left-118 size-236 rounded-full border border-line" />
      <span className="absolute inset-y-0 left-(--cell) w-px bg-line" />
      <span className="absolute inset-y-0 right-(--cell) hidden w-px bg-line lg:block" />
      <span className="absolute top-58 left-(--cell) size-1 -translate-x-1/2 bg-ink-faint" />
      <span className="absolute bottom-[calc(var(--cell)*2)] left-(--cell) size-1 -translate-x-1/2 bg-ink-faint" />
      <span className="absolute right-(--cell) bottom-[calc(var(--cell)*2)] hidden size-1 translate-x-1/2 bg-ink-faint lg:block" />

      <span
        className="absolute top-(--navigation-height) left-0 w-12 translate-x-[calc(var(--travel)*1cqw)] -translate-y-1 transition-[translate] duration-2000 ease-in-out"
        style={{ "--travel": scene.clawTravel } as CSSProperties}
      >
        <Sprite art={claw} className="w-full animate-hover" />
      </span>
      <span
        className="absolute top-(--navigation-height) left-0 flex w-9 translate-x-[calc(var(--travel)*1cqw)] flex-col items-center transition-[translate] duration-2000 ease-in-out"
        style={{ "--travel": hookSpan - scene.clawTravel } as CSSProperties}
      >
        <Sprite art={hook} className="w-full" />
        <Sprite art={crate} className="-mt-1 w-8 animate-hover" />
      </span>

      {blocks.map((block) => {
        const placement = lastPlacement(block.identifier, sceneIndex);
        if (placement === undefined) {
          return null;
        }
        const isVisible = scene.placements[block.identifier] !== undefined;
        const isSecondary = block.side === "right" && placement.column > 0;
        const entrance = block.shape === "diamond" ? "animate-pop" : "animate-fall";
        return (
          <span
            key={block.identifier}
            className={`absolute bottom-0 size-(--cell) -translate-y-[calc(var(--row)*var(--cell))] ${slide} ${sides[block.side]} ${isSecondary ? "hidden lg:block" : ""}`}
            style={position(placement.column, placement.row)}
          >
            <span
              className={`block transition-[background-color,opacity] duration-700 ${shapes[block.shape]} ${tones[placement.tone]} ${isVisible ? entrance : "opacity-0"}`}
            />
          </span>
        );
      })}

      <span
        className={`absolute bottom-0 left-0 flex w-(--cell) -translate-y-[calc(var(--row)*var(--cell))] justify-center ${slide}`}
        style={position(0, scene.riderRow)}
      >
        <Flipbook frames={robot} className="w-10 lg:w-14" />
      </span>
      <span
        className={`absolute bottom-0 left-2 w-9 translate-x-[calc((var(--column)+0.5)*var(--cell))] lg:left-4 lg:w-12 ${slide}`}
        style={position(stepColumn, 0)}
      >
        <Sprite art={pot} className="w-full" />
      </span>
      <span className="absolute bottom-0 left-[calc(var(--cell)*3.5)] hidden w-24 lg:block">
        <Flipbook frames={smoke} className="absolute bottom-full left-[62%] w-5" />
        <Sprite art={factory} className="block w-full" />
      </span>
      <span className="absolute right-[calc(var(--cell)*2+1rem)] bottom-0 hidden items-end gap-2 lg:flex">
        <span className="flex flex-col items-center">
          <Sprite art={crate} className="w-7" />
          <span className="flex">
            <Sprite art={crate} className="w-7" />
            <Sprite art={crate} className="w-7" />
          </span>
        </span>
        <Sprite art={laptop} className="w-14" />
      </span>
      <span className="absolute top-(--navigation-height) left-1/2 flex h-7 w-44 -translate-x-1/2 items-center justify-between rounded-b-xl border-x border-b border-line bg-notch px-3">
        <span className="flex gap-1">
          <span className="size-2.5 rounded-sm bg-violet-500" />
          <span className="size-2.5 rounded-sm bg-sky-500" />
          <span className="size-2.5 rounded-sm bg-mint-500" />
        </span>
        <span className="size-1.5 animate-blink rounded-full bg-sun-500" />
      </span>
    </div>
  );
}
