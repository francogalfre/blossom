import { text } from "@blossom/javascript";

const MARKS = /\p{M}/gu;

export function plain(value: string, maximumLength: number): string | null {
  return text.line(value.normalize("NFD").replace(MARKS, ""), maximumLength);
}
