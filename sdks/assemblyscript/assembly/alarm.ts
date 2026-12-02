import { Alarm, AlarmReply } from "../generated/contract";
import { alarm as alarmFunction } from "./host/user";
import { Reply, answered, exchanged, refused, stored } from "./reply";

export namespace alarm {
  export function set(at: u64): Reply<Alarm> {
    const request = new Alarm();
    request.at = at;
    request.hasAt = true;
    return rung(request);
  }

  export function clear(): Reply<Alarm> {
    return rung(new Alarm());
  }
}

function rung(request: Alarm): Reply<Alarm> {
  const asked = stored(request);
  const value = exchanged(asked, alarmFunction(asked));
  const reply = AlarmReply.decode(value);
  if (reply === null) {
    return refused<Alarm>(null);
  }
  const answer = reply.answered;
  if (answer === null) {
    return refused<Alarm>(reply.refused);
  }
  return answered<Alarm>(answer);
}
