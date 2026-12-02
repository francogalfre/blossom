import {
  type Alert,
  type Block,
  type Button,
  type Indicator,
  type Moment,
  type Panel,
  type Plugin,
  Refusal,
  SECOND_CONTRACT_VERSION,
  alarm,
  clock,
  storage,
} from "@blossom/javascript";

import { type Choice, SETTINGS, chosen } from "./choice";
import { FOCUSES_BEFORE_THE_LONG_BREAK, FRESH, type Kept, type Phase, read, written } from "./kept";

const NAME = "Focus";
const SECONDS_IN_A_MINUTE = 60;
const SECONDS_IN_A_DAY = 86_400;
const SHORTEST_ALARM = 60;
const LONGEST_ALARM = SECONDS_IN_A_DAY;
const ALERTS_OFF = "Alerts are off, so it cannot tell you when a focus or a break ends";
const COMMANDS = [
  { commandId: "start", title: "Start" },
  { commandId: "pause", title: "Pause" },
  { commandId: "resume", title: "Resume" },
  { commandId: "reset", title: "Reset" },
  { commandId: "skip", title: "Skip to the next" },
];
const WORDS: Record<Phase, string> = { focus: "Focus", break: "Break", long: "Long break" };

interface Turn {
  kept: Kept;
  now: Moment;
  choice: Choice;
  isAlerting: boolean;
}

export interface Focus {
  plugin: Plugin;
  wake: () => Alert | null;
}

export function focus(): Focus {
  return {
    plugin: {
      describe: () => ({
        contractVersion: SECOND_CONTRACT_VERSION,
        displayName: NAME,
        contributions: { indicator: true, commands: COMMANDS, panel: true },
        permissions: { alerts: true },
        settings: SETTINGS,
      }),
      indicator: () => {
        const turn = taken((kept) => kept);
        return turn === null ? { label: NAME, value: "No clock" } : indicated(turn);
      },
      command: (commandIdentifier) => {
        const turn = taken((kept, now, choice) => commanded(commandIdentifier, kept, now, choice));
        return turn === null ? unclocked() : shown(turn);
      },
      panel: () => {
        const turn = taken((kept) => kept);
        return turn === null ? unclocked() : shown(turn);
      },
    },
    wake: () => {
      const heard: { ended: Phase | null } = { ended: null };
      const turn = taken((kept) => {
        heard.ended = kept.ended;
        return { ...kept, ended: null };
      });
      return turn === null || heard.ended === null ? null : said(heard.ended, turn);
    },
  };
}

function taken(change: (kept: Kept, now: number, choice: Choice) => Kept): Turn | null {
  const moment = clock.now();
  if (!("answered" in moment)) {
    return null;
  }
  const now = moment.answered;
  const choice = chosen();
  const recalled = storage.recall();
  const text = "answered" in recalled ? recalled.answered : "";
  const kept = change(settled(read(text, now.seconds), now, choice), now.seconds, choice);
  const next = written(kept);
  if (next !== text) {
    storage.remember(next);
  }
  const rung = kept.mode === "running" ? alarm.set(alarmed(kept.end, now.seconds)) : alarm.clear();
  const isAlerting = !("refused" in rung && rung.refused === Refusal.notGranted);
  return { kept, now, choice, isAlerting };
}

function settled(kept: Kept, now: Moment, choice: Choice): Kept {
  if (kept.mode !== "running" || now.seconds < kept.end) {
    return kept;
  }
  const tallied = kept.phase === "focus" ? done(kept, now.offsetSeconds) : kept;
  const cycle =
    kept.phase === "focus" ? (tallied.cycle + 1) % FOCUSES_BEFORE_THE_LONG_BREAK : tallied.cycle;
  const phase: Phase = kept.phase !== "focus" ? "focus" : cycle === 0 ? "long" : "break";
  const end = kept.end + length(phase, choice);
  const goesOn = choice.continues && now.seconds < end;
  return {
    ...tallied,
    phase,
    cycle,
    mode: goesOn ? "running" : "ready",
    end: goesOn ? end : 0,
    left: 0,
    ended: kept.phase,
  };
}

function done(kept: Kept, offset: number): Kept {
  const day = dayOf(kept.end, offset);
  return { ...kept, day, count: day === kept.day ? kept.count + 1 : 1 };
}

function commanded(command: string, kept: Kept, now: number, choice: Choice): Kept {
  const started = (phase: Phase): Kept => ({
    ...kept,
    phase,
    mode: "running",
    end: now + length(phase, choice),
    left: 0,
  });
  switch (command) {
    case "start":
      return kept.mode === "idle" || kept.mode === "ready" ? started(kept.phase) : kept;
    case "pause":
      return kept.mode === "running"
        ? { ...kept, mode: "paused", left: kept.end - now, end: 0 }
        : kept;
    case "resume":
      if (kept.mode === "paused") {
        return { ...kept, mode: "running", end: now + kept.left, left: 0 };
      }
      return kept.mode === "ready" ? started(kept.phase) : kept;
    case "reset":
      return { ...FRESH, day: kept.day, count: kept.count };
    case "skip":
      return { ...started(kept.phase === "focus" ? "break" : "focus"), ended: null };
    default:
      return kept;
  }
}

function indicated(turn: Turn): Indicator {
  const { kept } = turn;
  const label = WORDS[kept.phase];
  switch (kept.mode) {
    case "idle":
      return { label, value: turn.isAlerting ? "Ready" : "Alerts off" };
    case "running":
      return { label, value: "Ending", timer: { until: kept.end } };
    case "paused":
      return { label, value: `Paused ${clockFace(kept.left)}` };
    case "ready":
      return { label, value: "Waiting to start" };
  }
}

function shown(turn: Turn): Panel {
  const { kept, now, choice } = turn;
  const word = WORDS[kept.phase];
  const minutes = length(kept.phase, choice) / SECONDS_IN_A_MINUTE;
  const blocks: Block[] = [];
  if (kept.mode === "running") {
    blocks.push({
      block: "timers",
      timers: [{ title: word, subtitle: placed(kept), timer: { until: kept.end } }],
    });
  }
  const today = kept.day === dayOf(now.seconds, now.offsetSeconds) ? kept.count : 0;
  blocks.push({
    block: "rows",
    rows: [
      { title: "Today", value: today === 1 ? "1 pomodoro" : `${today} pomodoros` },
      { title: "Long break", value: `After ${FOCUSES_BEFORE_THE_LONG_BREAK - kept.cycle} more` },
    ],
  });
  blocks.push({ block: "buttons", buttons: buttons(turn) });
  const notes = [...choice.notes, ...(turn.isAlerting ? [] : [ALERTS_OFF])];
  if (notes.length > 0) {
    blocks.push({ block: "chips", chips: notes.map((label) => ({ label })) });
  }
  const subtitles: Record<Kept["mode"], string> = {
    idle: `Start a focus of ${counted(minutes)}`,
    running: `${word}, ends at ${hourOf(kept.end, now.offsetSeconds)}`,
    paused: `${word}, paused with ${clockFace(kept.left)} left`,
    ready: `${word} of ${counted(minutes)} is next`,
  };
  return { title: NAME, subtitle: subtitles[kept.mode], blocks };
}

function buttons(turn: Turn): Button[] {
  const skip = {
    label: turn.kept.phase === "focus" ? "Skip to the break" : "Back to focus",
    commandId: "skip",
  };
  const reset = { label: "Reset", commandId: "reset" };
  switch (turn.kept.mode) {
    case "idle":
      return [{ label: "Start", commandId: "start" }, skip];
    case "running":
      return [{ label: "Pause", commandId: "pause" }, skip, reset];
    case "paused":
      return [{ label: "Resume", commandId: "resume" }, skip, reset];
    case "ready":
      return [{ label: "Start", commandId: "start" }, skip, reset];
  }
}

function said(ended: Phase, turn: Turn): Alert {
  const { kept, choice } = turn;
  const next = length(kept.phase, choice) / SECONDS_IN_A_MINUTE;
  const waits = kept.mode === "ready" ? " Start it when you are ready." : "";
  if (ended === "focus") {
    return { title: "Focus is over.", detail: `Take ${counted(next)}.${waits}` };
  }
  return { title: "Break is over.", detail: `Back to focus.${waits}` };
}

function placed(kept: Kept): string {
  if (kept.phase !== "focus") {
    return "Then focus";
  }
  return `Pomodoro ${kept.cycle + 1} of ${FOCUSES_BEFORE_THE_LONG_BREAK}`;
}

function unclocked(): Panel {
  return {
    title: NAME,
    subtitle: "The clock of the Mac could not be read",
    blocks: [{ block: "chips", chips: [{ label: "No clock" }] }],
  };
}

function length(phase: Phase, choice: Choice): number {
  return phase === "focus" ? choice.focus : phase === "break" ? choice.break : choice.long;
}

function alarmed(end: number, now: number): number {
  return Math.min(Math.max(end, now + SHORTEST_ALARM), now + LONGEST_ALARM);
}

function dayOf(seconds: number, offset: number): number {
  return Math.floor((seconds + offset) / SECONDS_IN_A_DAY);
}

function hourOf(seconds: number, offset: number): string {
  const minutes = Math.floor(
    ((((seconds + offset) % SECONDS_IN_A_DAY) + SECONDS_IN_A_DAY) % SECONDS_IN_A_DAY) /
      SECONDS_IN_A_MINUTE,
  );
  return `${two(Math.floor(minutes / 60))}:${two(minutes % 60)}`;
}

function clockFace(seconds: number): string {
  return `${two(Math.floor(seconds / SECONDS_IN_A_MINUTE))}:${two(seconds % SECONDS_IN_A_MINUTE)}`;
}

function counted(minutes: number): string {
  return minutes === 1 ? "1 minute" : `${minutes} minutes`;
}

function two(value: number): string {
  return String(value).padStart(2, "0");
}
