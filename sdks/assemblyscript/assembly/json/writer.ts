const QUOTE: i32 = 0x22;
const BACKSLASH: i32 = 0x5c;
const SPACE: i32 = 0x20;
const HEXADECIMAL_DIGITS = "0123456789abcdef";

export class JsonWriter {
  private parts: string[] = [];
  private isFirst: boolean[] = [];

  openFields(): void {
    this.separate();
    this.parts.push("{");
    this.isFirst.push(true);
  }

  closeFields(): void {
    this.isFirst.pop();
    this.parts.push("}");
  }

  openItems(): void {
    this.separate();
    this.parts.push("[");
    this.isFirst.push(true);
  }

  closeItems(): void {
    this.isFirst.pop();
    this.parts.push("]");
  }

  name(name: string): void {
    this.string(name);
    this.parts.push(":");
    this.isFirst[this.isFirst.length - 1] = true;
  }

  string(text: string): void {
    this.separate();
    this.parts.push(quoted(text));
  }

  natural(number: u64): void {
    this.separate();
    this.parts.push(number.toString());
  }

  whole(number: i64): void {
    this.separate();
    this.parts.push(number.toString());
  }

  boolean(isTrue: boolean): void {
    this.separate();
    this.parts.push(isTrue ? "true" : "false");
  }

  strings(texts: string[]): void {
    this.openItems();
    for (let index = 0; index < texts.length; index++) {
      this.string(texts[index]);
    }
    this.closeItems();
  }

  map(entries: Map<string, string>): void {
    this.openFields();
    const keys = entries.keys();
    for (let index = 0; index < keys.length; index++) {
      this.name(keys[index]);
      this.string(entries.get(keys[index]));
    }
    this.closeFields();
  }

  written(): string {
    return this.parts.join("");
  }

  private separate(): void {
    const depth = this.isFirst.length;
    if (depth == 0) {
      return;
    }
    if (this.isFirst[depth - 1]) {
      this.isFirst[depth - 1] = false;
      return;
    }
    this.parts.push(",");
  }
}

function quoted(text: string): string {
  const parts: string[] = ['"'];
  let start = 0;
  for (let index = 0; index < text.length; index++) {
    const character = text.charCodeAt(index);
    if (character != QUOTE && character != BACKSLASH && character >= SPACE) {
      continue;
    }
    parts.push(text.substring(start, index));
    parts.push(escaped(character));
    start = index + 1;
  }
  parts.push(text.substring(start));
  parts.push('"');
  return parts.join("");
}

function escaped(character: i32): string {
  if (character == QUOTE) {
    return '\\"';
  }
  if (character == BACKSLASH) {
    return "\\\\";
  }
  return (
    "\\u00" +
    HEXADECIMAL_DIGITS.charAt(character >> 4) +
    HEXADECIMAL_DIGITS.charAt(character & 0x0f)
  );
}
