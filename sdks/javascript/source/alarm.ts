import type { Alarm } from "../generated/contract";
import { type Reply, asked, sent } from "./host";

function rung(request: Alarm): Reply<Alarm> {
  return asked(() => blossom.alarm(sent(request)));
}

export const alarm = {
  set(at: number): Reply<Alarm> {
    return rung({ at });
  },

  clear(): Reply<Alarm> {
    return rung({});
  },
};
