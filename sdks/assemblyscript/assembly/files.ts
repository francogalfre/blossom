import {
  FileRequest,
  FolderEntry,
  FolderRequest,
  ListReply,
  ReadReply,
} from "../generated/contract";
import { list, read } from "./host/user";
import { Reply, answered, exchanged, refused, stored } from "./reply";

export namespace files {
  export function readText(path: string): Reply<string> {
    const request = new FileRequest();
    request.path = path;
    return readRequest(request);
  }

  export function readWindow(path: string, from: u64): Reply<string> {
    const request = new FileRequest();
    request.path = path;
    request.from = from;
    request.hasFrom = true;
    return readRequest(request);
  }

  export function entries(path: string): Reply<FolderEntry[]> {
    const request = new FolderRequest();
    request.path = path;
    const asked = stored(request);
    const value = exchanged(asked, list(asked));
    const reply = ListReply.decode(value);
    if (reply === null) {
      return refused<FolderEntry[]>(null);
    }
    const content = reply.answered;
    if (content === null) {
      return refused<FolderEntry[]>(reply.refused);
    }
    return answered<FolderEntry[]>(content.entries);
  }
}

function readRequest(request: FileRequest): Reply<string> {
  const asked = stored(request);
  const value = exchanged(asked, read(asked));
  const reply = ReadReply.decode(value);
  if (reply === null) {
    return refused<string>(null);
  }
  const content = reply.answered;
  if (content === null) {
    return refused<string>(reply.refused);
  }
  return answered<string>(content.text);
}
