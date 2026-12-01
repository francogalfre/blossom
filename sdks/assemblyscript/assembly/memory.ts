import {
  alloc,
  error_set,
  free,
  input_length,
  input_load_u64,
  input_load_u8,
  length,
  load_u64,
  load_u8,
  output_set,
  store_u64,
  store_u8,
} from "./host/env";
import { parsedBytes } from "./json/parser";
import { JsonValue } from "./json/value";

const WORD: usize = 8;

export function input(): JsonValue | null {
  const size = <usize>input_length();
  const bytes = heap.alloc(size);
  let index: usize = 0;
  for (; index + WORD <= size; index += WORD) {
    store<u64>(bytes + index, input_load_u64(<u64>index));
  }
  for (; index < size; index++) {
    store<u8>(bytes + index, input_load_u8(<u64>index));
  }
  return parsedAndFreed(bytes, size);
}

export function output(text: string): void {
  const stored = allocated(text);
  output_set(stored, length(stored));
}

export function fail(reason: string): void {
  error_set(allocated(reason));
}

export function allocated(text: string): u64 {
  const buffer = String.UTF8.encode(text, false, String.UTF8.ErrorMode.REPLACE);
  const size = <usize>buffer.byteLength;
  const start = changetype<usize>(buffer);
  const offset = alloc(<u64>size);
  let index: usize = 0;
  for (; index + WORD <= size; index += WORD) {
    store_u64(offset + <u64>index, load<u64>(start + index));
  }
  for (; index < size; index++) {
    store_u8(offset + <u64>index, load<u8>(start + index));
  }
  return offset;
}

export function released(offset: u64): JsonValue | null {
  if (offset == 0) {
    return null;
  }
  __collect();
  const size = <usize>length(offset);
  const bytes = heap.alloc(size);
  let index: usize = 0;
  for (; index + WORD <= size; index += WORD) {
    store<u64>(bytes + index, load_u64(offset + <u64>index));
  }
  for (; index < size; index++) {
    store<u8>(bytes + index, load_u8(offset + <u64>index));
  }
  free(offset);
  return parsedAndFreed(bytes, size);
}

export function discard(offset: u64): void {
  free(offset);
}

function parsedAndFreed(bytes: usize, size: usize): JsonValue | null {
  const value = parsedBytes(bytes, size);
  heap.free(bytes);
  return value;
}
