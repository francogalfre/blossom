import {
  Alert,
  Block,
  Button,
  Chip,
  Command,
  Indicator,
  Panel,
  Plugin,
  PluginManifest,
  SECOND_CONTRACT_VERSION,
  TimedRow,
  Timer,
  alarm,
  clock,
  register,
  storage,
} from "@blossom/assemblyscript";

export { command, describe, indicator, panel, wake } from "@blossom/assemblyscript";

const NAME = "Kettle";
const BREW = "brew";
const STEEPING_SECONDS: u64 = 180;
const LONGEST_MOMENT_LENGTH = 12;
const NO_MOMENT: u64 = 0;

class Kettle extends Plugin {
  describe(): PluginManifest {
    const brew = new Command();
    brew.commandId = BREW;
    brew.title = "Brew";
    const manifest = new PluginManifest();
    manifest.contractVersion = SECOND_CONTRACT_VERSION;
    manifest.displayName = NAME;
    manifest.contributions.indicator = true;
    manifest.contributions.commands = [brew];
    manifest.contributions.panel = true;
    manifest.permissions.alerts = true;
    return manifest;
  }

  indicator(): Indicator | null {
    const end = steeping();
    const indicator = new Indicator();
    indicator.label = NAME;
    indicator.value = end == NO_MOMENT ? "Cold" : "Ready";
    if (end != NO_MOMENT) {
      indicator.timer = Timer.until(end);
    }
    return indicator;
  }

  command(commandIdentifier: string): Panel | null {
    const seconds = now();
    if (commandIdentifier == BREW && seconds != NO_MOMENT) {
      const end = seconds + STEEPING_SECONDS;
      storage.remember(end.toString());
      alarm.set(end);
    }
    return this.panel();
  }

  panel(): Panel | null {
    const end = steeping();
    const panel = new Panel();
    panel.title = NAME;
    if (end == NO_MOMENT) {
      const chip = new Chip();
      chip.label = "Nothing steeping";
      panel.blocks = [Block.chips([chip])];
    } else {
      const row = new TimedRow();
      row.title = "Steeping";
      row.timer = Timer.until(end);
      panel.blocks = [Block.timers([row])];
    }
    const brew = new Button();
    brew.label = "Brew";
    brew.commandId = BREW;
    panel.blocks.push(Block.buttons([brew]));
    return panel;
  }

  wake(): Alert | null {
    const seconds = now();
    const end = ready();
    if (seconds == NO_MOMENT || end == NO_MOMENT || seconds < end) {
      return null;
    }
    storage.remember("");
    const alert = new Alert();
    alert.title = "The tea is ready.";
    return alert;
  }
}

function now(): u64 {
  const moment = clock.now().answer;
  return moment === null ? NO_MOMENT : <u64>moment.seconds;
}

function ready(): u64 {
  const text = storage.recall().answer;
  if (text === null || text.length == 0 || text.length > LONGEST_MOMENT_LENGTH) {
    return NO_MOMENT;
  }
  let end: u64 = 0;
  for (let index = 0; index < text.length; index++) {
    const digit = text.charCodeAt(index) - 48;
    if (digit < 0 || digit > 9) {
      return NO_MOMENT;
    }
    end = end * 10 + <u64>digit;
  }
  return end;
}

function steeping(): u64 {
  const seconds = now();
  const end = ready();
  return seconds != NO_MOMENT && end > seconds && end <= seconds + STEEPING_SECONDS
    ? end
    : NO_MOMENT;
}

register(new Kettle());
