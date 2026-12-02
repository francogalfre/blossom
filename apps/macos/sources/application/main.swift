import AppKit

signal(SIGPIPE, SIG_IGN)

switch CommandLine.arguments.dropFirst().first {
case "--selftest":
  exit(SelfTest.run())
default:
  let delegate = ApplicationDelegate()
  NSApplication.shared.delegate = delegate
  NSApplication.shared.run()
}
