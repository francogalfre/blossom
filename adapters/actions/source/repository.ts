const segment = String.raw`(?!\.+(?:/|$))[A-Za-z0-9._-]+`;
const ownerAndName = new RegExp(String.raw`^[A-Za-z0-9][A-Za-z0-9._-]*(?:/${segment}){1,2}$`, "u");

export function isRepository(text: string): boolean {
  return ownerAndName.test(text);
}
