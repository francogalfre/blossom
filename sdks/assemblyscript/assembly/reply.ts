import { Refusal } from "../generated/contract";
import { JsonValue } from "./json/value";
import { JsonWriter } from "./json/writer";
import { free } from "./host/kernel";
import { allocated, released } from "./memory";

export class Reply<Answer> {
  answer: Answer | null;
  refusal: string | null;

  constructor(answer: Answer | null, refusal: string | null) {
    this.answer = answer;
    this.refusal = refusal;
  }
}

export function answered<Answer>(answer: Answer): Reply<Answer> {
  return new Reply<Answer>(answer, null);
}

export function refused<Answer>(refusal: string | null): Reply<Answer> {
  return new Reply<Answer>(null, refusal === null ? Refusal.failed : refusal);
}

export function stored<Request>(request: Request): u64 {
  const writer = new JsonWriter();
  request.encode(writer);
  return allocated(writer.written());
}

export function exchanged(request: u64, offset: u64): JsonValue | null {
  const reply = released(offset);
  free(request);
  return reply;
}
