import AppKit

signal(SIGPIPE, SIG_IGN)

switch CommandLine.arguments.dropFirst().first {
case "--selftest":
  exit(SelfTest.run())
case "--uninstall":
  exit(Removal.run(removesBackups: CommandLine.arguments.contains("--remove-backups")))
default:
  let delegate = ApplicationDelegate()
  NSApplication.shared.delegate = delegate
  NSApplication.shared.run()
}
