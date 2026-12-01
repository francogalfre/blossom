const ESCAPE = "\\";
const DOUBLE_QUOTE = '"';
const SINGLE_QUOTE = "'";

export function value(text: string, table: string, key: string): string | null {
  let current = "";
  const lines = text.split("\n");
  for (let index = 0; index < lines.length; index++) {
    const line = lines[index].trim();
    const header = headerOf(line);
    if (header !== null) {
      current = header;
      continue;
    }
    const equals = line.indexOf("=");
    if (current == table && equals >= 0 && line.substring(0, equals).trim() == key) {
      return quoted(line.substring(equals + 1).trim());
    }
  }
  return null;
}

export function hasTable(text: string, table: string): boolean {
  const lines = text.split("\n");
  for (let index = 0; index < lines.length; index++) {
    const header = headerOf(lines[index].trim());
    if (header !== null && (header == table || header.startsWith(table + "."))) {
      return true;
    }
  }
  return false;
}

function headerOf(line: string): string | null {
  if (!line.startsWith("[")) {
    return null;
  }
  const inside = line.substring(1);
  const closing = inside.indexOf("]");
  if (closing < 0) {
    return inside.trim();
  }
  return inside.substring(0, closing).trim();
}

function quoted(written: string): string | null {
  const quote = written.charAt(0);
  if (quote != DOUBLE_QUOTE && quote != SINGLE_QUOTE) {
    return null;
  }
  const read: string[] = [];
  for (let index = 1; index < written.length; index++) {
    const character = written.charAt(index);
    if (character == quote) {
      return read.join("");
    }
    if (character == ESCAPE && quote == DOUBLE_QUOTE) {
      index++;
      if (index < written.length) {
        read.push(written.charAt(index));
      }
      continue;
    }
    read.push(character);
  }
  return null;
}
