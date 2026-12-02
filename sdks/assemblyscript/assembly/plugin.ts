import { Alert, Indicator, Panel, PluginManifest } from "../generated/contract";

export abstract class Plugin {
  abstract describe(): PluginManifest;

  indicator(): Indicator | null {
    return null;
  }

  command(_commandIdentifier: string): Panel | null {
    return null;
  }

  panel(): Panel | null {
    return null;
  }

  wake(): Alert | null {
    return null;
  }
}
