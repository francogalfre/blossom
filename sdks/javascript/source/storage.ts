import type { KeptText } from "../generated/contract";
import { type Reply, asked, mapped, sent } from "./host";

export const storage = {
  recall(): Reply<string> {
    const reply = asked<KeptText>(() => blossom.recall());
    return mapped(reply, (kept) => kept.text);
  },

  remember(text: string): Reply<string> {
    const request: KeptText = { text };
    const reply = asked<KeptText>(() => blossom.remember(sent(request)));
    return mapped(reply, (kept) => kept.text);
  },
};
