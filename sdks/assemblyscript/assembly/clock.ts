import { Moment, NowReply } from "../generated/contract";
import { now as nowFunction } from "./host/user";
import { released } from "./memory";
import { Reply, answered, refused } from "./reply";

export namespace clock {
  export function now(): Reply<Moment> {
    const value = released(nowFunction());
    const reply = NowReply.decode(value);
    if (reply === null) {
      return refused<Moment>(null);
    }
    const moment = reply.answered;
    if (moment === null) {
      return refused<Moment>(reply.refused);
    }
    return answered<Moment>(moment);
  }
}
