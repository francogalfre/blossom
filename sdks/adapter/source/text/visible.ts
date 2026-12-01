const charactersThatActOrHide = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}⁥]/gu;
const shortEscapes = new Map([
  ["\n", "\\n"],
  ["\r", "\\r"],
  ["\t", "\\t"],
]);
const lastCodePointOfFourDigits = 0xff_ff;

export function withEveryCharacterVisible(text: string): string {
  return text.replace(
    charactersThatActOrHide,
    (character) => shortEscapes.get(character) ?? codePointEscapeOf(character),
  );
}

function codePointEscapeOf(character: string): string {
  const codePoint = character.codePointAt(0) ?? 0;
  const digits = codePoint.toString(16);
  return codePoint > lastCodePointOfFourDigits ? `\\u{${digits}}` : `\\u${digits.padStart(4, "0")}`;
}
