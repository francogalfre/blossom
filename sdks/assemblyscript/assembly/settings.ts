import { SettingsReply } from "../generated/contract";
import { settings as settingsFunction } from "./host/user";
import { released } from "./memory";
import { Reply, answered, refused } from "./reply";

export namespace settings {
  export function values(): Reply<Map<string, string>> {
    const value = released(settingsFunction());
    const reply = SettingsReply.decode(value);
    if (reply === null) {
      return refused<Map<string, string>>(null);
    }
    const kept = reply.answered;
    if (kept === null) {
      return refused<Map<string, string>>(reply.refused);
    }
    return answered<Map<string, string>>(kept.values);
  }
}
