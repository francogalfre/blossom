const KEPT = /[!-~À-ÖØ-öø-ɏ]+/gu;

export function plain(original: string, maximumLength: number): string | null {
  const words = original.normalize("NFC").match(KEPT) ?? [];
  const joined = words.join(" ").substring(0, maximumLength).trimEnd();
  return joined.length === 0 ? null : joined;
}
