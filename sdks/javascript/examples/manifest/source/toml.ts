const ESCAPE = "\\";
const QUOTES = ['"', "'"];

export function value(text: string, table: string, key: string): string | null {
  let current = "";
  for (const line of lines(text)) {
    const header = headerOf(line);
    if (header !== null) {
      current = header;
      continue;
    }
    const equals = line.indexOf("=");
    if (current === table && equals >= 0 && line.substring(0, equals).trim() === key) {
      return quoted(line.substring(equals + 1).trim());
    }
  }
  return null;
}

export function hasTable(text: string, table: string): boolean {
  return lines(text).some((line) => {
    const header = headerOf(line);
    return header !== null && (header === table || header.startsWith(`${table}.`));
  });
}

function lines(text: string): string[] {
  return text.split("\n").map((line) => line.trim());
}

function headerOf(line: string): string | null {
  if (!line.startsWith("[")) {
    return null;
  }
  const inside = line.substring(1);
  const closing = inside.indexOf("]");
  return (closing < 0 ? inside : inside.substring(0, closing)).trim();
}

function quoted(written: string): string | null {
  const quote = written.charAt(0);
  if (!QUOTES.includes(quote)) {
    return null;
  }
  let read = "";
  for (let index = 1; index < written.length; index += 1) {
    const character = written.charAt(index);
    if (character === quote) {
      return read;
    }
    if (character === ESCAPE && quote === QUOTES[0]) {
      index += 1;
      read += written.charAt(index);
      continue;
    }
    read += character;
  }
  return null;
}
