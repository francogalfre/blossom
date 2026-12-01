import type { NetworkRequest, NetworkResponse } from "../generated/contract";
import { type Reply, asked, sent } from "./host";

function fetched(request: NetworkRequest): Reply<NetworkResponse> {
  return asked(() => blossom.fetch(sent(request)));
}

export const network = {
  get(url: string, headers: Record<string, string> = {}): Reply<NetworkResponse> {
    return fetched({ url, headers });
  },

  getAnswering(
    url: string,
    headers: Record<string, string>,
    names: string[],
  ): Reply<NetworkResponse> {
    return fetched({ url, headers, answerHeaders: names });
  },

  post(
    url: string,
    headers: Record<string, string>,
    contentType: string,
    body: string,
  ): Reply<NetworkResponse> {
    return fetched({ url, headers, post: { contentType, body } });
  },
};
