const ownerAndName = /^[A-Za-z0-9][A-Za-z0-9._-]*(?:\/[A-Za-z0-9._-]+){1,2}$/u;

export function isRepository(text: string): boolean {
  return ownerAndName.test(text);
}
