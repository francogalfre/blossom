import {
  type Indicator,
  type Panel,
  SECOND_CONTRACT_VERSION,
  alarm,
  clock,
  plugin,
  storage,
  waking,
} from "@blossom/javascript";

const NAME = "Kettle";
const BREW = "brew";
const STEEPING_SECONDS = 180;
const MOMENT = /^[0-9]{1,12}$/;

function now(): number | null {
  const moment = clock.now();
  return "answered" in moment ? moment.answered.seconds : null;
}

function ready(): number | null {
  const kept = storage.recall();
  const text = "answered" in kept ? kept.answered : "";
  return MOMENT.test(text) ? Number(text) : null;
}

function steeping(): number | null {
  const seconds = now();
  const end = ready();
  const isSteeping =
    seconds !== null && end !== null && end > seconds && end <= seconds + STEEPING_SECONDS;
  return isSteeping ? end : null;
}

function indicated(): Indicator {
  const end = steeping();
  return end === null
    ? { label: NAME, value: "Cold" }
    : { label: NAME, value: "Ready", timer: { until: end } };
}

function shown(): Panel {
  const end = steeping();
  return {
    title: NAME,
    blocks: [
      end === null
        ? { block: "chips", chips: [{ label: "Nothing steeping" }] }
        : { block: "timers", timers: [{ title: "Steeping", timer: { until: end } }] },
      { block: "buttons", buttons: [{ label: "Brew", commandId: BREW }] },
    ],
  };
}

export const { describe, indicator, command, panel } = plugin({
  describe: () => ({
    contractVersion: SECOND_CONTRACT_VERSION,
    displayName: NAME,
    contributions: { indicator: true, commands: [{ commandId: BREW, title: "Brew" }], panel: true },
    permissions: { alerts: true },
  }),
  indicator: indicated,
  command: (commandIdentifier) => {
    const seconds = now();
    if (commandIdentifier === BREW && seconds !== null) {
      const end = seconds + STEEPING_SECONDS;
      storage.remember(String(end));
      alarm.set(end);
    }
    return shown();
  },
  panel: shown,
});

export const wake = waking(() => {
  const seconds = now();
  const end = ready();
  if (seconds === null || end === null || seconds < end) {
    return null;
  }
  storage.remember("");
  return { title: "The tea is ready." };
});
