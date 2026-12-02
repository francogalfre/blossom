import { plugin } from "@blossom/javascript";

import { coins } from "./coins";

export const { describe, indicator, command, panel } = plugin(coins());
