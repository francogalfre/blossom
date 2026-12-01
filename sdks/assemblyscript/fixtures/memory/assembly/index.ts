import {
  FilesPermission,
  Indicator,
  Plugin,
  PluginManifest,
  files,
  register,
} from "@blossom/assemblyscript";

export { command, describe, indicator, panel } from "@blossom/assemblyscript";

const GRANTED = "~/granted";
const BULKY = "~/granted/bulky.txt";
const READ_COUNT = 12;

class Memory extends Plugin {
  describe(): PluginManifest {
    const granted = new FilesPermission();
    granted.paths = [GRANTED];
    const manifest = new PluginManifest();
    manifest.displayName = "Memory";
    manifest.contributions.indicator = true;
    manifest.permissions.files = granted;
    return manifest;
  }

  indicator(): Indicator | null {
    const indicator = new Indicator();
    indicator.label = "Memory";
    indicator.value = "read " + READ_COUNT.toString() + " times";
    for (let count = 0; count < READ_COUNT; count++) {
      const refusal = files.readText(BULKY).refusal;
      if (refusal !== null) {
        indicator.value = refusal;
        return indicator;
      }
    }
    return indicator;
  }
}

register(new Memory());
