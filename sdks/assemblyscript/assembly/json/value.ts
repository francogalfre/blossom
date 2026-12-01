export enum JsonKind {
  Null,
  Boolean,
  Number,
  Text,
  Items,
  Fields,
}

const MINUS: i32 = 0x2d;
const ZERO: i32 = 0x30;
const NINE: i32 = 0x39;
const HIGHEST_NATURAL = "18446744073709551615";
const HIGHEST_WHOLE = "9223372036854775807";
const LOWEST_WHOLE_DIGITS = "9223372036854775808";

export class JsonValue {
  kind: JsonKind = JsonKind.Null;
  isTrue: boolean = false;
  text: string = "";
  items: JsonValue[] = [];
  names: string[] = [];
  values: JsonValue[] = [];

  static ofKind(kind: JsonKind): JsonValue {
    const value = new JsonValue();
    value.kind = kind;
    return value;
  }

  static ofText(kind: JsonKind, text: string): JsonValue {
    const value = JsonValue.ofKind(kind);
    value.text = text;
    return value;
  }

  static ofBoolean(isTrue: boolean): JsonValue {
    const value = JsonValue.ofKind(JsonKind.Boolean);
    value.isTrue = isTrue;
    return value;
  }

  field(name: string): JsonValue | null {
    for (let index = this.names.length - 1; index >= 0; index--) {
      if (this.names[index] == name) {
        return this.values[index];
      }
    }
    return null;
  }

  string(): string | null {
    return this.kind == JsonKind.Text ? this.text : null;
  }

  isWhole(): boolean {
    if (!this.hasOnlyDigits()) {
      return false;
    }
    const isNegative = this.text.charCodeAt(0) == MINUS;
    const digits = isNegative ? this.text.substring(1) : this.text;
    return fitsIn(digits, isNegative ? LOWEST_WHOLE_DIGITS : HIGHEST_WHOLE);
  }

  isNatural(): boolean {
    return (
      this.hasOnlyDigits() && this.text.charCodeAt(0) != MINUS && fitsIn(this.text, HIGHEST_NATURAL)
    );
  }

  private hasOnlyDigits(): boolean {
    if (this.kind != JsonKind.Number || this.text.length == 0) {
      return false;
    }
    for (let index = 0; index < this.text.length; index++) {
      const character = this.text.charCodeAt(index);
      const isDigit = character >= ZERO && character <= NINE;
      if (!isDigit && !(index == 0 && character == MINUS && this.text.length > 1)) {
        return false;
      }
    }
    return true;
  }

  natural(): u64 {
    return U64.parseInt(this.text, 10);
  }

  whole(): i64 {
    return I64.parseInt(this.text, 10);
  }
}

function fitsIn(digits: string, highest: string): boolean {
  return digits.length < highest.length || (digits.length == highest.length && digits <= highest);
}
