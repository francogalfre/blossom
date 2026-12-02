import AppKit

signal(SIGPIPE, SIG_IGN)

if CommandLine.arguments.dropFirst().contains("--uninstall") {
  exit(Removal.run(removesBackups: CommandLine.arguments.contains("--remove-backups")))
}

let delegate = ApplicationDelegate()
NSApplication.shared.delegate = delegate
NSApplication.shared.run()
