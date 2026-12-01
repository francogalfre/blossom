import {
  Block,
  Chip,
  Indicator,
  Panel,
  Plugin,
  PluginManifest,
  register,
} from "@blossom/assemblyscript";

export { command, describe, indicator, panel } from "@blossom/assemblyscript";

const NAME = "Template";
const READY = "Ready";

class TemplatePlugin extends Plugin {
  describe(): PluginManifest {
    const manifest = new PluginManifest();
    manifest.displayName = NAME;
    manifest.contributions.indicator = true;
    manifest.contributions.panel = true;
    return manifest;
  }

  indicator(): Indicator | null {
    const indicator = new Indicator();
    indicator.label = NAME;
    indicator.value = READY;
    return indicator;
  }

  panel(): Panel | null {
    const ready = new Chip();
    ready.label = READY;
    const panel = new Panel();
    panel.title = NAME;
    panel.blocks = [Block.chips([ready])];
    return panel;
  }
}

register(new TemplatePlugin());
