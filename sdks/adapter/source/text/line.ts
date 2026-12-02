const charactersThatBreakALine = /[\p{Cc}\p{Zl}\p{Zp}]/gu;
const charactersThatHide = /(?![\u200c\u200d])[\p{Cf}\u2065]/gu;
const runsOfSpace = /\s+/gu;
const ellipsis = "…";
const shortestKeptPart = 0.5;

export function shortLine(text: string, longest: number): string | undefined {
  const line = text
    .replace(charactersThatBreakALine, " ")
    .replace(charactersThatHide, "")
    .replace(runsOfSpace, " ")
    .trim();
  if (line === "") {
    return undefined;
  }
  const characters = Array.from(line);
  if (characters.length <= longest) {
    return line;
  }
  const kept = characters.slice(0, longest - 1).join("");
  const lastSpace = kept.lastIndexOf(" ");
  const cut = lastSpace >= kept.length * shortestKeptPart ? kept.slice(0, lastSpace) : kept;
  return `${cut.trimEnd()}${ellipsis}`;
}
