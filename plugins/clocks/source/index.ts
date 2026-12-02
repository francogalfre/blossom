import { plugin } from "@blossom/javascript";

import { clocks } from "./clocks";

export const { describe, indicator, command, panel } = plugin(clocks());
