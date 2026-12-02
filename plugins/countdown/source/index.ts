import { plugin } from "@blossom/javascript";

import { countdown } from "./countdown";

export const { describe, indicator, command, panel } = plugin(countdown());
