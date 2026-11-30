import AppKit

signal(SIGPIPE, SIG_IGN)

let delegate = ApplicationDelegate()
NSApplication.shared.delegate = delegate
NSApplication.shared.run()
