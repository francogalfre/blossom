const exitCodeOfMissingAuthentication = 4;

export class CommandFailure extends Error {
  constructor(exitCode: number, errors: string) {
    super(explanationOf(exitCode, errors));
  }
}

function explanationOf(exitCode: number, errors: string): string {
  if (exitCode === exitCodeOfMissingAuthentication) {
    return "gh is not signed in to github, run gh auth login";
  }
  const firstLine = errors
    .split("\n")
    .find((line) => /^\S/u.test(line) && !line.startsWith("hint:"));
  return `gh ended with code ${exitCode}: ${firstLine?.trim() ?? "no message"}`;
}
