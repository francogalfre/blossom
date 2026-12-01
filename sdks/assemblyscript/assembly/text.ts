const FIRST_VISIBLE: i32 = 0x21;
const LAST_VISIBLE: i32 = 0x7e;

export namespace text {
  export function line(original: string, maximumLength: i32): string | null {
    const words: string[] = [];
    let start = -1;
    for (let index = 0; index <= original.length; index++) {
      const isVisible =
        index < original.length &&
        original.charCodeAt(index) >= FIRST_VISIBLE &&
        original.charCodeAt(index) <= LAST_VISIBLE;
      if (isVisible && start < 0) {
        start = index;
      } else if (!isVisible && start >= 0) {
        words.push(original.substring(start, index));
        start = -1;
      }
    }
    const joined = words.join(" ").substring(0, maximumLength).trimEnd();
    return joined.length == 0 ? null : joined;
  }
}
