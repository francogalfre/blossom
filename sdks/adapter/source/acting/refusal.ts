export type RefusalReason = "unable" | "unknown" | "held";

const codes: Record<RefusalReason, number> = {
  unable: -32601,
  unknown: -32002,
  held: -32010,
};

const internalError = -32603;

export class SessionRefusal extends Error {
  readonly reason: RefusalReason;

  constructor(reason: RefusalReason, message: string) {
    super(message);
    this.reason = reason;
  }
}

export function errorOf(thrown: unknown): { code: number; message: string } {
  if (thrown instanceof SessionRefusal) {
    return { code: codes[thrown.reason], message: thrown.message };
  }
  return { code: internalError, message: String(thrown) };
}
