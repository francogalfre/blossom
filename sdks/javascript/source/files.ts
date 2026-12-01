import type { FileContent, FileRequest, FolderContent, FolderEntry } from "../generated/contract";
import { type Reply, asked, mapped, sent } from "./host";

function read(request: FileRequest): Reply<string> {
  const reply = asked<FileContent>(() => blossom.read(sent(request)));
  return mapped(reply, (content) => content.text);
}

export const files = {
  readText(path: string): Reply<string> {
    return read({ path });
  },

  readWindow(path: string, from: number): Reply<string> {
    return read({ path, from });
  },

  entries(path: string): Reply<FolderEntry[]> {
    const reply = asked<FolderContent>(() => blossom.list(sent({ path })));
    return mapped(reply, (content) => content.entries);
  },
};
