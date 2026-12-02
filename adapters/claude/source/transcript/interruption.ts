import { isRecord } from "@blossom/adapter";

const markOfAnInterruption = "[Request interrupted by user";
const lineFeed = "\n";

export function endOfTheMarkOfAnInterruption(
  end: string,
  startsInsideALine: boolean,
): number | undefined {
  const lines = end.split(lineFeed);
  lines.pop();
  const firstWholeLine = startsInsideALine ? 1 : 0;
  let endOfTheLine = end.lastIndexOf(lineFeed) + lineFeed.length;
  for (let index = lines.length - 1; index >= firstWholeLine; index -= 1) {
    const line = lines[index] ?? "";
    const entry = parsed(line);
    if (entry === undefined) {
      return undefined;
    }
    if (isAMessageOfTheSession(entry)) {
      return entry.type === "user" && isTheMarkOfAnInterruption(entry.message)
        ? endOfTheLine
        : undefined;
    }
    endOfTheLine -= line.length + lineFeed.length;
  }
  return undefined;
}

function parsed(line: string): unknown {
  try {
    return JSON.parse(line);
  } catch {
    return undefined;
  }
}

function isAMessageOfTheSession(
  entry: unknown,
): entry is { type: "user" | "assistant"; message: unknown } {
  return (
    isRecord(entry) &&
    (entry.type === "user" || entry.type === "assistant") &&
    entry.isSidechain !== true
  );
}

function isTheMarkOfAnInterruption(message: unknown): boolean {
  if (!isRecord(message) || !Array.isArray(message.content) || message.content.length !== 1) {
    return false;
  }
  const [block]: unknown[] = message.content;
  return (
    isRecord(block) &&
    block.type === "text" &&
    typeof block.text === "string" &&
    block.text.startsWith(markOfAnInterruption)
  );
}
