import { shortLine } from "../text/line.ts";

const longestTitle = 60;
const scannedLength = 4096;
const marksOfACommandToTheAgent = ["/", "!"];
const endsOfALine = /\r\n|[\n\r\v\f\u0085\u2028\u2029]/u;
const aLetter = /\p{L}/u;
const aSpace = /\s/u;
const separatorsOfAPath = /[/\\]/u;

export function titleOfPrompt(prompt: string): string | undefined {
  const scanned = withoutAHalfCharacterAtTheEnd(prompt.slice(0, scannedLength));
  const start = scanned.trimStart();
  if (marksOfACommandToTheAgent.some((mark) => start.startsWith(mark))) {
    return undefined;
  }
  const line = scanned.split(endsOfALine).find((candidate) => aLetter.test(candidate));
  const title = line === undefined ? undefined : shortLine(line, longestTitle);
  return title === undefined || isALonePath(title) ? undefined : title;
}

function isALonePath(title: string): boolean {
  return !aSpace.test(title) && separatorsOfAPath.test(title);
}

function withoutAHalfCharacterAtTheEnd(text: string): string {
  const last = text.charCodeAt(text.length - 1);
  return last >= 0xd8_00 && last <= 0xdb_ff ? text.slice(0, -1) : text;
}
