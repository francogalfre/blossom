import { KeptText, RememberReply } from "../generated/contract";
import { recall as recallFunction, remember as rememberFunction } from "./host/user";
import { released } from "./memory";
import { Reply, answered, exchanged, refused, stored } from "./reply";

export namespace storage {
  export function recall(): Reply<string> {
    return kept(RememberReply.decode(released(recallFunction())));
  }

  export function remember(text: string): Reply<string> {
    const request = new KeptText();
    request.text = text;
    const asked = stored(request);
    return kept(RememberReply.decode(exchanged(asked, rememberFunction(asked))));
  }
}

function kept(reply: RememberReply | null): Reply<string> {
  if (reply === null) {
    return refused<string>(null);
  }
  const answer = reply.answered;
  if (answer === null) {
    return refused<string>(reply.refused);
  }
  return answered<string>(answer.text);
}
