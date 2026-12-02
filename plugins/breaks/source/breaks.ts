import {
  type Alert,
  type Block,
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
import { type Kept, read, written } from "./kept";

const NAME = "Breaks";
const LABEL = "Next break";
const SECONDS_IN_A_MINUTE = 60;
const SECONDS_IN_A_DAY = 86_400;
const SNOOZE = 10 * SECONDS_IN_A_MINUTE;
const SHORTEST_ALARM = 60;
const LONGEST_ALARM = SECONDS_IN_A_DAY;
const FARTHEST = SECONDS_IN_A_DAY + 2 * 240 * SECONDS_IN_A_MINUTE + SNOOZE;
const ALERTS_OFF = "Alerts are off, so it cannot remind you";
const SKIPPED = "The next break is skipped";
const COMMANDS = [
  { commandId: "snooze", title: "Snooze 10 minutes" },
  { commandId: "skip", title: "Skip the next break" },
];
const STANDING = {
  name: "Stand up and stretch",
  alert: { title: "Time to stand up.", detail: "Stand up, stretch and walk for a few minutes." },
};
const RESTING = {
  name: "Rest your eyes",
  alert: { title: "Rest your eyes.", detail: "Look at something far away for 20 seconds." },
};

interface Turn {
  kept: Kept;
  now: Moment;
  choice: Choice;
  isAlerting: boolean;
}

export interface Breaks {
  plugin: Plugin;
  wake: () => Alert | null;
}

export function breaks(): Breaks {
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
        return turn === null ? { label: LABEL, value: "No clock" } : indicated(turn);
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
      const heard: { alert: Alert | null } = { alert: null };
      const turn = taken((kept) => {
        if (!kept.isDue) {
          return kept;
        }
        heard.alert = kind(kept.count).alert;
        return { ...kept, count: kept.count + 1, isDue: false };
      });
      return turn === null ? null : heard.alert;
    },
  };
}

function taken(change: (kept: Kept, now: Moment, choice: Choice) => Kept): Turn | null {
  const moment = clock.now();
  if (!("answered" in moment)) {
    return null;
  }
  const now = moment.answered;
  const choice = chosen();
  const recalled = storage.recall();
  const text = "answered" in recalled ? recalled.answered : "";
  const kept = change(settled(read(text), now, choice), now, choice);
  const next = written(kept);
  if (next !== text) {
    storage.remember(next);
  }
  const at = Math.min(
    Math.max(kept.next, now.seconds + SHORTEST_ALARM),
    now.seconds + LONGEST_ALARM,
  );
  const rung = alarm.set(at);
  const isAlerting = !("refused" in rung && rung.refused === Refusal.notGranted);
  return { kept, now, choice, isAlerting };
}

function settled(kept: Kept | null, now: Moment, choice: Choice): Kept {
  const isSound =
    kept !== null &&
    kept.next <= now.seconds + FARTHEST &&
    isWithin(kept.next, now.offsetSeconds, choice);
  const sound: Kept = isSound
    ? kept
    : {
        next: scheduled(now.seconds, now.offsetSeconds, choice),
        count: kept?.count ?? 0,
        isSkipping: false,
        isDue: false,
      };
  if (now.seconds < sound.next) {
    return sound;
  }
  return {
    ...sound,
    next: scheduled(now.seconds, now.offsetSeconds, choice),
    isSkipping: false,
    isDue: !sound.isSkipping,
  };
}

function commanded(command: string, kept: Kept, now: Moment, choice: Choice): Kept {
  switch (command) {
    case "snooze":
      return {
        ...kept,
        next: placed(now.seconds + SNOOZE, now.offsetSeconds, choice),
        isDue: false,
      };
    case "skip":
      return { ...kept, isSkipping: true };
    default:
      return kept;
  }
}

function indicated(turn: Turn): Indicator {
  if (!turn.isAlerting) {
    return { label: LABEL, value: "Needs alerts" };
  }
  return { label: LABEL, value: "Now", timer: { until: turn.kept.next } };
}

function shown(turn: Turn): Panel {
  const { kept, choice } = turn;
  const [opens, closes] = choice.hours.split("-");
  const minutes = choice.interval / SECONDS_IN_A_MINUTE;
  const notes = [
    ...(kept.isSkipping ? [SKIPPED] : []),
    ...choice.notes,
    ...(turn.isAlerting ? [] : [ALERTS_OFF]),
  ];
  const blocks: Block[] = [
    {
      block: "timers",
      timers: [{ title: LABEL, subtitle: kind(kept.count).name, timer: { until: kept.next } }],
    },
    {
      block: "buttons",
      buttons: COMMANDS.map((command) => ({ label: command.title, commandId: command.commandId })),
    },
  ];
  if (notes.length > 0) {
    blocks.push({ block: "chips", chips: notes.map((label) => ({ label })) });
  }
  return {
    title: NAME,
    subtitle: `Every ${minutes} ${minutes === 1 ? "minute" : "minutes"}, from ${opens} to ${closes}`,
    blocks,
  };
}

function unclocked(): Panel {
  return {
    title: NAME,
    subtitle: "The clock of the Mac could not be read",
    blocks: [{ block: "chips", chips: [{ label: "No clock" }] }],
  };
}

function kind(count: number): { name: string; alert: Alert } {
  return count % 2 === 0 ? STANDING : RESTING;
}

function scheduled(from: number, offset: number, choice: Choice): number {
  return placed(from + choice.interval, offset, choice);
}

function placed(candidate: number, offset: number, choice: Choice): number {
  if (isWithin(candidate, offset, choice)) {
    return candidate;
  }
  const opening = openingAfter(candidate, offset, choice);
  const first = opening + choice.interval;
  return isWithin(first, offset, choice)
    ? first
    : opening + (choice.closes - choice.opens) - SECONDS_IN_A_MINUTE;
}

function isWithin(seconds: number, offset: number, choice: Choice): boolean {
  const time = timeOfDay(seconds, offset);
  return time >= choice.opens && time < choice.closes;
}

function openingAfter(seconds: number, offset: number, choice: Choice): number {
  const time = timeOfDay(seconds, offset);
  const midnight = seconds - time;
  return time < choice.opens ? midnight + choice.opens : midnight + SECONDS_IN_A_DAY + choice.opens;
}

function timeOfDay(seconds: number, offset: number): number {
  return (((seconds + offset) % SECONDS_IN_A_DAY) + SECONDS_IN_A_DAY) % SECONDS_IN_A_DAY;
}
