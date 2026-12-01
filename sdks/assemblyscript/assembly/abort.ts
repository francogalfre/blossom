import { fail } from "./memory";

export function aborted(
  message: string | null,
  fileName: string | null,
  lineNumber: u32,
  columnNumber: u32,
): void {
  fail(
    (message === null ? "aborted" : message) +
      " at " +
      (fileName === null ? "?" : fileName) +
      ":" +
      lineNumber.toString() +
      ":" +
      columnNumber.toString(),
  );
  unreachable();
}
