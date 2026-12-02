import { basename } from "node:path";
import { shortLine } from "./line.ts";

const longestFileName = 60;

export function fileNameOf(path: string): string | undefined {
  return shortLine(basename(path.trim()), longestFileName);
}
