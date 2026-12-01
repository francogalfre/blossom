import type {
  CommandInvocation,
  CommandResult,
  Indicator,
  Panel,
  PluginManifest,
} from "../generated/contract";

export interface Plugin {
  describe(): PluginManifest;
  indicator?(): Indicator | null;
  command?(commandIdentifier: string): Panel | null;
  panel?(): Panel | null;
}

export interface Exports {
  describe(): string;
  indicator(): string;
  command(input: string): string;
  panel(): string;
}

const NO_PANEL = "this plugin has no panel to show";
const UNREADABLE_INVOCATION = "the command it was asked for could not be read";
const INEXACT_NUMBER =
  "a number in an answer must be a whole number from 0 to 2^53 - 1, which JavaScript holds exactly";

export function plugin(definition: Plugin): Exports {
  return {
    describe: () => written(definition.describe()),
    indicator: () => written(definition.indicator?.() ?? null),
    command: (input) => {
      const result: CommandResult = { panel: definition.command?.(invoked(input)) ?? null };
      return written(result);
    },
    panel: () => {
      const shown = definition.panel?.() ?? null;
      if (shown === null) {
        throw new Error(NO_PANEL);
      }
      return written(shown);
    },
  };
}

function invoked(input: string): string {
  const invocation = JSON.parse(input) as Partial<CommandInvocation> | null;
  if (typeof invocation?.commandId !== "string") {
    throw new TypeError(UNREADABLE_INVOCATION);
  }
  return invocation.commandId;
}

function written(answer: unknown): string {
  return JSON.stringify(answer, (_, value: unknown) => {
    if (typeof value === "number" && !(Number.isSafeInteger(value) && value >= 0)) {
      throw new RangeError(INEXACT_NUMBER);
    }
    return value;
  });
}
