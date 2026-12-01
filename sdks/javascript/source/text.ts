const FIRST_VISIBLE = 0x21;
const LAST_VISIBLE = 0x7e;

export const text = {
  line(original: string, maximumLength: number): string | null {
    const words: string[] = [];
    let start = -1;
    for (let index = 0; index <= original.length; index += 1) {
      const code = index < original.length ? original.charCodeAt(index) : 0;
      const isVisible = code >= FIRST_VISIBLE && code <= LAST_VISIBLE;
      if (isVisible && start < 0) {
        start = index;
      } else if (!isVisible && start >= 0) {
        words.push(original.substring(start, index));
        start = -1;
      }
    }
    const joined = words.join(" ").substring(0, maximumLength).trimEnd();
    return joined.length === 0 ? null : joined;
  },
};
