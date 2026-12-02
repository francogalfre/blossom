import { plugin, waking } from "@blossom/javascript";

import { focus } from "./focus";

const pomodoro = focus();

export const { describe, indicator, command, panel } = plugin(pomodoro.plugin);
export const wake = waking(pomodoro.wake);
