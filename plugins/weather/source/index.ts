import { plugin } from "@blossom/javascript";

import { weather } from "./weather";

export const { describe, indicator, command, panel } = plugin(weather());
