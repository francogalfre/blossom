import { JsonKind } from "./kind";
import { JsonValue } from "./value";

const DEEPEST_NESTING: i32 = 127;
const QUOTE: i32 = 0x22;
const BACKSLASH: i32 = 0x5c;
const SLASH: i32 = 0x2f;
const COMMA: i32 = 0x2c;
const COLON: i32 = 0x3a;
const OPENING_BRACE: i32 = 0x7b;
const CLOSING_BRACE: i32 = 0x7d;
const OPENING_BRACKET: i32 = 0x5b;
const CLOSING_BRACKET: i32 = 0x5d;
const MINUS: i32 = 0x2d;
const PLUS: i32 = 0x2b;
const POINT: i32 = 0x2e;
const ZERO: i32 = 0x30;
const ONE: i32 = 0x31;
const NINE: i32 = 0x39;
const SPACE: i32 = 0x20;
const TAB: i32 = 0x09;
const LINE_FEED: i32 = 0x0a;
const CARRIAGE_RETURN: i32 = 0x0d;
const BACKSPACE: i32 = 0x08;
const FORM_FEED: i32 = 0x0c;
const LOWERCASE_B: i32 = 0x62;
const LOWERCASE_E: i32 = 0x65;
const LOWERCASE_F: i32 = 0x66;
const LOWERCASE_N: i32 = 0x6e;
const LOWERCASE_R: i32 = 0x72;
const LOWERCASE_T: i32 = 0x74;
const LOWERCASE_U: i32 = 0x75;
const UPPERCASE_E: i32 = 0x45;
const FIRST_HIGH_SURROGATE: i32 = 0xd800;
const FIRST_LOW_SURROGATE: i32 = 0xdc00;
const LAST_LOW_SURROGATE: i32 = 0xdfff;
const FIRST_SUPPLEMENTARY_POINT: i32 = 0x10000;
const NO_CHARACTER: i32 = -1;
const OUTSIDE_ASCII: i32 = 0x80;
const TWO_BYTES: i32 = 0xc0;
const THREE_BYTES: i32 = 0xe0;
const FOUR_BYTES: i32 = 0xf0;
const CONTINUATION: i32 = 0x3f;
const WORD: usize = 8;
const HALF_WORD: usize = 4;
const EVERY_BYTE: u64 = ((<u64>0x01010101) << 32) | <u64>0x01010101;
const HIGHEST_BIT_OF_EVERY_BYTE: u64 = ((<u64>0x80808080) << 32) | <u64>0x80808080;
const BYTE: u64 = 0xff;

export function parse(text: string): JsonValue | null {
  const bytes = String.UTF8.encode(text, false, String.UTF8.ErrorMode.REPLACE);
  return parsedBytes(changetype<usize>(bytes), <usize>bytes.byteLength);
}

export function parsedBytes(start: usize, size: usize): JsonValue | null {
  const parser = new Parser(start, size);
  parser.skipSpace();
  const value = parser.value(0);
  if (value === null) {
    return null;
  }
  parser.skipSpace();
  return parser.isAtEnd() ? value : null;
}

class Parser {
  start: usize;
  size: usize;
  position: usize = 0;

  constructor(start: usize, size: usize) {
    this.start = start;
    this.size = size;
  }

  isAtEnd(): boolean {
    return this.position >= this.size;
  }

  skipSpace(): void {
    while (!this.isAtEnd()) {
      const character = this.peek();
      if (
        character != SPACE &&
        character != TAB &&
        character != LINE_FEED &&
        character != CARRIAGE_RETURN
      ) {
        return;
      }
      this.position++;
    }
  }

  value(depth: i32): JsonValue | null {
    const character = this.peek();
    if (character == OPENING_BRACE) {
      return depth < DEEPEST_NESTING ? this.fields(depth + 1) : null;
    }
    if (character == OPENING_BRACKET) {
      return depth < DEEPEST_NESTING ? this.items(depth + 1) : null;
    }
    if (character == QUOTE) {
      const text = this.string();
      if (text === null) {
        return null;
      }
      return JsonValue.ofText(JsonKind.Text, text);
    }
    if (this.isWord("true")) {
      return JsonValue.ofBoolean(true);
    }
    if (this.isWord("false")) {
      return JsonValue.ofBoolean(false);
    }
    if (this.isWord("null")) {
      return JsonValue.ofKind(JsonKind.Null);
    }
    return this.number();
  }

  private peek(): i32 {
    if (this.isAtEnd()) {
      return NO_CHARACTER;
    }
    return <i32>load<u8>(this.start + this.position);
  }

  private isWord(word: string): boolean {
    const length = <usize>word.length;
    if (this.position + length > this.size) {
      return false;
    }
    for (let index: usize = 0; index < length; index++) {
      if (<i32>load<u8>(this.start + this.position + index) != word.charCodeAt(<i32>index)) {
        return false;
      }
    }
    this.position += length;
    return true;
  }

  private fields(depth: i32): JsonValue | null {
    const value = JsonValue.ofKind(JsonKind.Fields);
    this.position++;
    this.skipSpace();
    if (this.peek() == CLOSING_BRACE) {
      this.position++;
      return value;
    }
    while (true) {
      if (this.peek() != QUOTE) {
        return null;
      }
      const name = this.string();
      if (name === null) {
        return null;
      }
      this.skipSpace();
      if (this.peek() != COLON) {
        return null;
      }
      this.position++;
      this.skipSpace();
      const field = this.value(depth);
      if (field === null) {
        return null;
      }
      value.names.push(name);
      value.values.push(field);
      this.skipSpace();
      const separator = this.peek();
      this.position++;
      if (separator == CLOSING_BRACE) {
        return value;
      }
      if (separator != COMMA) {
        return null;
      }
      this.skipSpace();
    }
  }

  private items(depth: i32): JsonValue | null {
    const value = JsonValue.ofKind(JsonKind.Items);
    this.position++;
    this.skipSpace();
    if (this.peek() == CLOSING_BRACKET) {
      this.position++;
      return value;
    }
    while (true) {
      const item = this.value(depth);
      if (item === null) {
        return null;
      }
      value.items.push(item);
      this.skipSpace();
      const separator = this.peek();
      this.position++;
      if (separator == CLOSING_BRACKET) {
        return value;
      }
      if (separator != COMMA) {
        return null;
      }
      this.skipSpace();
    }
  }

  private string(): string | null {
    const bytes = this.start;
    const size = this.size;
    const first = this.position + 1;
    let position = first;
    while (position < size) {
      if (position + WORD <= size && isPlain(load<u64>(bytes + position))) {
        position += WORD;
        continue;
      }
      const character = <i32>load<u8>(bytes + position);
      if (character == QUOTE) {
        this.position = position + 1;
        return decoded(bytes + first, position - first);
      }
      if (character == BACKSLASH) {
        this.position = position;
        return this.escapedString(first);
      }
      if (character < SPACE) {
        return null;
      }
      position++;
    }
    return null;
  }

  private escapedString(first: usize): string | null {
    const end = this.closingQuote();
    if (end < 0) {
      return null;
    }
    const text = changetype<string>(__new((<usize>end - first) << 1, idof<string>()));
    const units = changetype<usize>(text);
    let size: usize = 0;
    this.position = first;
    while (this.position < <usize>end) {
      const character = this.peek();
      this.position++;
      if (character < SPACE) {
        return null;
      }
      const point = character == BACKSLASH ? this.escapedPoint() : this.decodedPoint(character);
      if (point < 0) {
        return null;
      }
      if (point < FIRST_SUPPLEMENTARY_POINT) {
        store<u16>(units + size, point);
        size += 2;
        continue;
      }
      const supplementary = point - FIRST_SUPPLEMENTARY_POINT;
      store<u16>(units + size, FIRST_HIGH_SURROGATE + (supplementary >> 10));
      store<u16>(units + size + 2, FIRST_LOW_SURROGATE + (supplementary & 0x3ff));
      size += 4;
    }
    this.position = <usize>end + 1;
    return changetype<string>(__renew(units, size));
  }

  private closingQuote(): isize {
    let position = this.position;
    while (position < this.size) {
      const character = <i32>load<u8>(this.start + position);
      if (character == QUOTE) {
        return <isize>position;
      }
      position += character == BACKSLASH ? 2 : 1;
    }
    return NO_CHARACTER;
  }

  private decodedPoint(lead: i32): i32 {
    if (lead < OUTSIDE_ASCII) {
      return lead;
    }
    const following = lead >= FOUR_BYTES ? 3 : lead >= THREE_BYTES ? 2 : 1;
    let point = lead & (following == 3 ? 0x07 : following == 2 ? 0x0f : 0x1f);
    if (lead < TWO_BYTES || this.position + <usize>following > this.size) {
      return NO_CHARACTER;
    }
    for (let index = 0; index < following; index++) {
      point = (point << 6) | (this.peek() & CONTINUATION);
      this.position++;
    }
    return point;
  }

  private escapedPoint(): i32 {
    const character = this.peek();
    this.position++;
    if (character == QUOTE || character == BACKSLASH || character == SLASH) {
      return character;
    }
    if (character == LOWERCASE_B) {
      return BACKSPACE;
    }
    if (character == LOWERCASE_F) {
      return FORM_FEED;
    }
    if (character == LOWERCASE_N) {
      return LINE_FEED;
    }
    if (character == LOWERCASE_R) {
      return CARRIAGE_RETURN;
    }
    if (character == LOWERCASE_T) {
      return TAB;
    }
    if (character != LOWERCASE_U) {
      return NO_CHARACTER;
    }
    const unit = this.hexadecimal();
    if (unit < FIRST_HIGH_SURROGATE || unit > LAST_LOW_SURROGATE) {
      return unit;
    }
    if (unit >= FIRST_LOW_SURROGATE || !this.isWord("\\u")) {
      return NO_CHARACTER;
    }
    const low = this.hexadecimal();
    if (low < FIRST_LOW_SURROGATE || low > LAST_LOW_SURROGATE) {
      return NO_CHARACTER;
    }
    return (
      FIRST_SUPPLEMENTARY_POINT +
      ((unit - FIRST_HIGH_SURROGATE) << 10) +
      (low - FIRST_LOW_SURROGATE)
    );
  }

  private hexadecimal(): i32 {
    if (this.position + 4 > this.size) {
      return NO_CHARACTER;
    }
    let unit = 0;
    for (let index = 0; index < 4; index++) {
      const digit = digitOf(this.peek());
      if (digit < 0) {
        return NO_CHARACTER;
      }
      unit = unit * 16 + digit;
      this.position++;
    }
    return unit;
  }

  private number(): JsonValue | null {
    const first = this.position;
    if (this.peek() == MINUS) {
      this.position++;
    }
    if (this.peek() == ZERO) {
      this.position++;
    } else if (this.peek() >= ONE && this.peek() <= NINE) {
      this.skipDigits();
    } else {
      return null;
    }
    if (this.peek() == POINT) {
      this.position++;
      if (!this.skipDigits()) {
        return null;
      }
    }
    if (this.peek() == LOWERCASE_E || this.peek() == UPPERCASE_E) {
      this.position++;
      if (this.peek() == PLUS || this.peek() == MINUS) {
        this.position++;
      }
      if (!this.skipDigits()) {
        return null;
      }
    }
    return JsonValue.ofText(JsonKind.Number, decoded(this.start + first, this.position - first));
  }

  private skipDigits(): boolean {
    const first = this.position;
    while (this.peek() >= ZERO && this.peek() <= NINE) {
      this.position++;
    }
    return this.position > first;
  }
}

function decoded(bytes: usize, size: usize): string {
  if (!isAscii(bytes, size)) {
    return String.UTF8.decodeUnsafe(bytes, size);
  }
  const text = changetype<string>(__new(size << 1, idof<string>()));
  const units = changetype<usize>(text);
  let index: usize = 0;
  for (; index + HALF_WORD <= size; index += HALF_WORD) {
    const four = <u64>load<u32>(bytes + index);
    const wide =
      (four & BYTE) |
      ((four & (BYTE << 8)) << 8) |
      ((four & (BYTE << 16)) << 16) |
      ((four & (BYTE << 24)) << 24);
    store<u64>(units + (index << 1), wide);
  }
  for (; index < size; index++) {
    store<u16>(units + (index << 1), <u16>load<u8>(bytes + index));
  }
  return text;
}

function isAscii(bytes: usize, size: usize): boolean {
  let index: usize = 0;
  for (; index + WORD <= size; index += WORD) {
    if ((load<u64>(bytes + index) & HIGHEST_BIT_OF_EVERY_BYTE) != 0) {
      return false;
    }
  }
  for (; index < size; index++) {
    if ((<i32>load<u8>(bytes + index) & OUTSIDE_ASCII) != 0) {
      return false;
    }
  }
  return true;
}

function isPlain(bytes: u64): boolean {
  return (
    !hasByteBelow(bytes, SPACE) &&
    !hasByteBelow(bytes ^ (EVERY_BYTE * <u64>QUOTE), 1) &&
    !hasByteBelow(bytes ^ (EVERY_BYTE * <u64>BACKSLASH), 1)
  );
}

function hasByteBelow(bytes: u64, bound: i32): boolean {
  return ((bytes - EVERY_BYTE * <u64>bound) & ~bytes & HIGHEST_BIT_OF_EVERY_BYTE) != 0;
}

function digitOf(character: i32): i32 {
  if (character >= ZERO && character <= NINE) {
    return character - ZERO;
  }
  const lowercase = character | 0x20;
  if (lowercase >= 0x61 && lowercase <= 0x66) {
    return lowercase - 0x61 + 10;
  }
  return NO_CHARACTER;
}
