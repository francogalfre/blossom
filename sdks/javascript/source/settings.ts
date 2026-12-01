import type { SettingValues } from "../generated/contract";
import { type Reply, asked, mapped } from "./host";

export const settings = {
  values(): Reply<Record<string, string>> {
    const reply = asked<SettingValues>(() => blossom.settings());
    return mapped(reply, (kept) => kept.values);
  },
};
