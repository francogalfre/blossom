import { FetchReply, NetworkPost, NetworkRequest, NetworkResponse } from "../generated/contract";
import { fetch } from "./host/user";
import { Reply, answered, exchanged, refused, stored } from "./reply";

export namespace network {
  export function get(url: string, headers: Map<string, string>): Reply<NetworkResponse> {
    return getAnswering(url, headers, []);
  }

  export function getAnswering(
    url: string,
    headers: Map<string, string>,
    names: string[],
  ): Reply<NetworkResponse> {
    const request = new NetworkRequest();
    request.url = url;
    request.headers = headers;
    request.answerHeaders = names;
    return fetched(request);
  }

  export function post(
    url: string,
    headers: Map<string, string>,
    contentType: string,
    body: string,
  ): Reply<NetworkResponse> {
    const sent = new NetworkPost();
    sent.contentType = contentType;
    sent.body = body;
    const request = new NetworkRequest();
    request.url = url;
    request.headers = headers;
    request.post = sent;
    return fetched(request);
  }
}

function fetched(request: NetworkRequest): Reply<NetworkResponse> {
  const asked = stored(request);
  const value = exchanged(asked, fetch(asked));
  const reply = FetchReply.decode(value);
  if (reply === null) {
    return refused<NetworkResponse>(null);
  }
  const response = reply.answered;
  if (response === null) {
    return refused<NetworkResponse>(reply.refused);
  }
  return answered<NetworkResponse>(response);
}
