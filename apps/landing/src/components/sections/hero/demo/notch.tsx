"use client";

import { motion } from "motion/react";
import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { Chip } from "@/components/notch/chip";
import { Detail } from "./detail";
import { Peek } from "./peek";
import { RequestPanel } from "./request";
import { Stack } from "./stack";
import type { Preferences } from "./preferences";
import { badgeOf, type DemoAction, type DemoState, elapsed, type Mode } from "./state";
import { adapterNamed } from "@/lib/data/adapters";
import { Tile } from "@/components/notch/tile";

type NotchProps = {
  state: DemoState;
  mode: Mode;
  preferences: Preferences;
  stageWidth: number;
  dispatch: (action: DemoAction) => void;
};

const camera = { width: 160, height: 40 };
const ear = 76;
const liveSide = 64;
const toastWidth = 360;
const panelWidth = 420;
const closingDelay = 300;
const spring = { type: "spring", stiffness: 420, damping: 38 } as const;

function widthOf(mode: Mode, stageWidth: number): { width: number; offset: number } {
  const panel = Math.min(panelWidth, stageWidth - 24);
  switch (mode.kind) {
    case "hardware":
      return { width: camera.width, offset: 0 };
    case "ear":
      return { width: camera.width + ear, offset: ear };
    case "live":
      return { width: camera.width + liveSide * 2, offset: 0 };
    case "toast":
      return { width: Math.min(toastWidth, stageWidth - 24), offset: 0 };
    default:
      return { width: panel, offset: 0 };
  }
}

function headerLabel(state: DemoState, mode: Mode): string {
  if (mode.kind === "peek") {
    return `${state.sessions.length} ${state.sessions.length === 1 ? "session" : "sessions"}`;
  }
  if (mode.kind === "request") {
    return `Request 1 of ${mode.waiting.length + 1}`;
  }
  if (mode.kind === "detail") {
    return "Session";
  }
  return "";
}

function Body({
  state,
  mode,
  preferences,
  dispatch,
}: {
  state: DemoState;
  mode: Mode;
  preferences: Preferences;
  dispatch: (action: DemoAction) => void;
}): ReactNode {
  switch (mode.kind) {
    case "toast": {
      const status = mode.session.status;
      const name = adapterNamed(mode.session.story.agent).name;
      return (
        <div className="flex items-center gap-2.5 px-4 pb-3">
          <Tile agent={mode.session.story.agent} className="size-6 rounded-tile" />
          <span className="flex min-w-0 flex-1 flex-col">
            <span className="truncate text-product font-semibold text-white">
              {status === "failed" ? `${name} failed` : `${name} is done`}
            </span>
            <span className="truncate text-product-small text-white/55">
              {mode.session.story.title}
            </span>
          </span>
          <Chip status={status} />
        </div>
      );
    }
    case "peek":
      return <Peek state={state} dispatch={dispatch} />;
    case "detail":
      return <Detail state={state} session={mode.session} dispatch={dispatch} />;
    case "request":
      return (
        <RequestPanel
          session={mode.session}
          waiting={mode.waiting}
          showsWhatItDoes={preferences.showsWhatRequestsDo}
          dispatch={dispatch}
        />
      );
    default:
      return null;
  }
}

function announcement(mode: Mode): string {
  if (mode.kind === "toast") {
    const name = adapterNamed(mode.session.story.agent).name;
    return mode.session.status === "failed" ? `${name} failed` : `${name} is done`;
  }
  if (mode.kind === "request") {
    return `${adapterNamed(mode.session.story.agent).name} needs you: ${mode.session.request?.title ?? ""}`;
  }
  return "";
}

export function Notch({ state, mode, preferences, stageWidth, dispatch }: NotchProps) {
  const body = useRef<HTMLDivElement>(null);
  const [bodyHeight, setBodyHeight] = useState(0);
  const [isArmed, setArmed] = useState(false);
  const closing = useRef<number | undefined>(undefined);
  const { width, offset } = widthOf(mode, stageWidth);
  const isOpen =
    mode.kind === "peek" ||
    mode.kind === "detail" ||
    mode.kind === "request" ||
    mode.kind === "toast";
  const isClosed = mode.kind === "hardware" || mode.kind === "ear" || mode.kind === "live";
  const badge = badgeOf(state.sessions);

  useLayoutEffect(() => {
    const element = body.current;
    if (element === null) {
      return;
    }
    const observer = new ResizeObserver(() => setBodyHeight(element.offsetHeight));
    observer.observe(element);
    setBodyHeight(element.offsetHeight);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!isArmed) {
      return;
    }
    function answer(event: KeyboardEvent) {
      const key = event.key.toLowerCase();
      if (mode.kind === "request") {
        const agent = mode.session.story.agent;
        const request = mode.session.request;
        if (request?.kind === "question") {
          const option = request.options[Number(key) - 1];
          if (option !== undefined) {
            event.preventDefault();
            dispatch({ type: "answer", agent, answer: `chose ${option}` });
          }
        } else if (key === "a" || key === "d") {
          event.preventDefault();
          dispatch({ type: "answer", agent, answer: key === "a" ? "allowed" : "reject" });
        }
        if (key === "escape" || key === "tab") {
          event.preventDefault();
          dispatch({ type: "postpone", agent });
        }
        return;
      }
      if (key === "escape" && mode.kind === "detail") {
        dispatch({ type: "open", panel: { kind: "peek" } });
      } else if (key === "escape" && mode.kind === "peek") {
        dispatch({ type: "open", panel: { kind: "none" } });
      }
    }
    window.addEventListener("keydown", answer);
    return () => window.removeEventListener("keydown", answer);
  }, [isArmed, mode, dispatch]);

  function enter() {
    window.clearTimeout(closing.current);
    setArmed(true);
    if (isClosed && state.sessions.length > 0) {
      dispatch({ type: "open", panel: { kind: "peek" } });
    }
  }

  function leave() {
    setArmed(false);
    closing.current = window.setTimeout(() => {
      if (state.panel.kind !== "none") {
        dispatch({ type: "open", panel: { kind: "none" } });
      }
    }, closingDelay);
  }

  const height = camera.height + (isOpen ? bodyHeight : 0);

  return (
    <div className="pointer-events-none absolute inset-x-0 top-0 z-40 flex justify-center">
      <motion.div
        role="region"
        aria-label="Blossom in the notch"
        onPointerEnter={enter}
        onPointerLeave={leave}
        onFocus={() => setArmed(true)}
        initial={false}
        animate={{ width, height, marginLeft: offset }}
        transition={spring}
        className="pointer-events-auto relative bg-black text-white [corner-shape:squircle]"
        style={{
          borderBottomLeftRadius: isOpen ? 24 : 16,
          borderBottomRightRadius: isOpen ? 24 : 16,
        }}
      >
        <span
          aria-hidden="true"
          className="absolute top-0 right-full size-2 bg-screen-corner-left"
        />
        <span
          aria-hidden="true"
          className="absolute top-0 left-full size-2 bg-screen-corner-right"
        />
        <div className="absolute inset-x-0 top-0 flex h-10 items-center justify-between px-3.5">
          <span className="flex items-center gap-1.5 text-product text-white/60">
            {mode.kind === "live" ? (
              <Tile agent={mode.session.story.agent} />
            ) : (
              headerLabel(state, mode)
            )}
          </span>
          <span className="flex items-center gap-1.5">
            {mode.kind === "live" ? (
              <>
                {mode.others > 0 ? (
                  <span className="text-product-small text-white/60">+{mode.others}</span>
                ) : null}
                <span className="text-product tabular-nums text-white/85">
                  {elapsed(state.clock - mode.session.startedAt)}
                </span>
                {badge !== undefined ? <Stack sessions={[]} badge={badge} /> : null}
              </>
            ) : mode.kind === "hardware" ? null : (
              <Stack sessions={state.sessions} badge={badge} />
            )}
          </span>
        </div>
        <div
          className="absolute inset-x-0 top-10 overflow-hidden"
          style={{ height: isOpen ? bodyHeight : 0 }}
        >
          <div ref={body} className="pt-1">
            <motion.div
              key={mode.kind === "request" ? `request ${mode.session.story.agent}` : mode.kind}
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              transition={{ duration: 0.18, delay: 0.06 }}
            >
              <Body state={state} mode={mode} preferences={preferences} dispatch={dispatch} />
            </motion.div>
          </div>
        </div>
      </motion.div>
      <span
        aria-hidden="true"
        className="pointer-events-none absolute top-5 left-1/2 size-2.5 -translate-1/2 rounded-full bg-notch-raised ring-1 ring-white/4"
      />
      <p aria-live="polite" className="sr-only">
        {announcement(mode)}
      </p>
    </div>
  );
}
