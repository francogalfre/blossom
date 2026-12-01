const secureWebPage = /^https:\/\/[!-.0-~][!-~]*$/u;

export function isSecureWebPage(address: string): boolean {
  return secureWebPage.test(address);
}

export function openInBrowser(address: string): void {
  if (isSecureWebPage(address)) {
    Bun.spawn(["/usr/bin/open", address], { stdin: "ignore", stdout: "ignore", stderr: "ignore" });
  }
}
