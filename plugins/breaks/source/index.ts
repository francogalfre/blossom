import { plugin, waking } from "@blossom/javascript";

import { breaks } from "./breaks";

const reminders = breaks();

export const { describe, indicator, command, panel } = plugin(reminders.plugin);
export const wake = waking(reminders.wake);
