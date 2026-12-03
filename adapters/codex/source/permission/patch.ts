import type { ToolCallContent } from "@blossom/adapter";

type Change = Extract<ToolCallContent, { type: "diff" }>;

interface Chunk {
  oldLines: string[];
  newLines: string[];
}

interface Read {
  changes: Change[];
  next: number;
}

const beginning = "*** Begin Patch";
const ending = "*** End Patch";
const environment = "*** Environment ID: ";
const addition = "*** Add File: ";
const update = "*** Update File: ";
const endOfFile = "*** End of File";
const startOfAMarker = "*** ";
const startOfAChunk = "@@";
const startOfAChunkWithContext = "@@ ";

export function changesOfPatch(patch: string): Change[] | undefined {
  const lines = patch.split("\n");
  if (lines.at(-1) === "") {
    lines.pop();
  }
  if (lines[0]?.trim() !== beginning || lines.at(-1)?.trim() !== ending) {
    return undefined;
  }
  const body = lines.slice(1, -1);
  const changes: Change[] = [];
  let index = body[0]?.startsWith(environment) ? 1 : 0;
  while (index < body.length) {
    const read = changesFrom(body, index);
    if (read === undefined) {
      return undefined;
    }
    changes.push(...read.changes);
    index = read.next;
  }
  return changes.length === 0 ? undefined : changes;
}

function changesFrom(body: string[], index: number): Read | undefined {
  const header = body[index] ?? "";
  if (header.startsWith(addition)) {
    return addedFrom(body, index + 1, header.slice(addition.length));
  }
  if (header.startsWith(update)) {
    return updatedFrom(body, index + 1, header.slice(update.length));
  }
  return undefined;
}

function addedFrom(body: string[], start: number, path: string): Read | undefined {
  const added: string[] = [];
  let index = start;
  for (let line = body[index]; line?.startsWith("+"); line = body[++index]) {
    added.push(line.slice(1));
  }
  return path === "" || added.length === 0
    ? undefined
    : {
        changes: [{ type: "diff", path, oldText: null, newText: `${added.join("\n")}\n` }],
        next: index,
      };
}

function updatedFrom(body: string[], start: number, path: string): Read | undefined {
  let chunk: Chunk = { oldLines: [], newLines: [] };
  const chunks = [chunk];
  let index = start;
  for (let line = body[index]; line !== undefined; line = body[++index]) {
    if (line === endOfFile) {
      continue;
    }
    if (line.startsWith(startOfAMarker)) {
      break;
    }
    if (line === startOfAChunk || line.startsWith(startOfAChunkWithContext)) {
      chunk = { oldLines: [], newLines: [] };
      chunks.push(chunk);
    } else if (line === "" || line.startsWith(" ")) {
      chunk.oldLines.push(line.slice(1));
      chunk.newLines.push(line.slice(1));
    } else if (line.startsWith("-")) {
      chunk.oldLines.push(line.slice(1));
    } else if (line.startsWith("+")) {
      chunk.newLines.push(line.slice(1));
    } else {
      return undefined;
    }
  }
  const changed = chunks.filter(
    (candidate) => candidate.oldLines.join("\n") !== candidate.newLines.join("\n"),
  );
  return path === "" || changed.length === 0
    ? undefined
    : {
        changes: changed.map((candidate) => ({
          type: "diff",
          path,
          oldText: candidate.oldLines.join("\n"),
          newText: candidate.newLines.join("\n"),
        })),
        next: index,
      };
}
