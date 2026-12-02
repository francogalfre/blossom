import AppKit

signal(SIGPIPE, SIG_IGN)

let arguments = CommandLine.arguments.dropFirst()
if arguments.contains("--selftest") {
  exit(SelfTest.run())
} else if arguments.contains("--uninstall") {
  exit(Removal.run(removesBackups: arguments.contains("--remove-backups")))
} else {
  let delegate = ApplicationDelegate()
  NSApplication.shared.delegate = delegate
  NSApplication.shared.run()
}
