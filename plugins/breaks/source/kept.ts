export interface Kept {
  next: number;
  count: number;
  isSkipping: boolean;
  isDue: boolean;
}

const LATEST_MOMENT = 253_402_300_799;

export function read(text: string): Kept | null {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return null;
  }
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return null;
  }
  const fields = value as Record<string, unknown>;
  const next = fields["next"];
  const count = fields["count"];
  const isSkipping = fields["skip"];
  const isDue = fields["due"];
  const isSound =
    typeof next === "number" &&
    Number.isSafeInteger(next) &&
    next >= 0 &&
    next <= LATEST_MOMENT &&
    typeof count === "number" &&
    Number.isSafeInteger(count) &&
    count >= 0 &&
    typeof isSkipping === "boolean" &&
    typeof isDue === "boolean";
  return isSound ? { next, count, isSkipping, isDue } : null;
}

export function written(kept: Kept): string {
  return JSON.stringify({
    next: kept.next,
    count: kept.count,
    skip: kept.isSkipping,
    due: kept.isDue,
  });
}
