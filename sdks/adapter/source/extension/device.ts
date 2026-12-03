const programThatListsProcesses = "/bin/ps";

export function deviceOfProcess(processIdentifier: number): string | undefined {
  const listed = Bun.spawnSync(
    [programThatListsProcesses, "-o", "tty=", "-p", String(processIdentifier)],
    { stdin: "ignore", stdout: "pipe", stderr: "ignore", env: {} },
  );
  return listed.success ? listed.stdout.toString().trim() || undefined : undefined;
}
