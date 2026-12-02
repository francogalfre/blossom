import Darwin
import Foundation
import Testing

@testable import Platform

struct TerminalJumpTests {
  final class Automation: TerminalAutomation, @unchecked Sendable {
    struct Run: Equatable {
      let script: TerminalScript
      let arguments: [String]
    }

    private let outcome: AutomationOutcome
    private(set) var runs: [Run] = []

    init(_ outcome: AutomationOutcome) {
      self.outcome = outcome
    }

    func run(_ script: TerminalScript, arguments: [String]) -> AutomationOutcome {
      runs.append(Run(script: script, arguments: arguments))
      return outcome
    }
  }

  final class Workspace: TerminalWorkspace, @unchecked Sendable {
    private let running: Set<String>
    private let applications: [Int32: String]
    private(set) var broughtForward: [String] = []
    private(set) var opened: [String] = []

    init(running: Set<String>, applications: [Int32: String] = [:]) {
      self.running = running
      self.applications = applications
    }

    func location(of bundleIdentifier: String) -> URL? { nil }

    func bringForward(_ bundleIdentifier: String) -> Bool {
      guard running.contains(bundleIdentifier) else { return false }
      broughtForward.append(bundleIdentifier)
      return true
    }

    func open(_ folder: URL, with bundleIdentifier: String) -> Bool {
      guard running.contains(bundleIdentifier) else { return false }
      opened.append("\(bundleIdentifier) \(folder.path)")
      return true
    }

    func regularApplication(of process: Int32) -> String? { applications[process] }

    func folder(of process: Int32, controlledBy device: String) -> URL? {
      process == 4821 && device == "/dev/ttys004"
        ? URL(fileURLWithPath: "/Users/you/blossom", isDirectory: true) : nil
    }
  }

  final class Programs: ProgramRunning, @unchecked Sendable {
    private(set) var runs: [[String]] = []

    func run(_ program: URL, arguments: [String], environment: [String: String]) -> ProgramResult? {
      runs.append([program.lastPathComponent] + arguments)
      return switch arguments.dropFirst(2).first {
      case "display-message": ProgramResult(status: 0, output: "main\n")
      case "list-clients":
        ProgramResult(status: 0, output: "/dev/ttys002\tother\n/dev/ttys009\tmain\n")
      default: ProgramResult(status: 0, output: "")
      }
    }
  }

  private static let hostileValues = [
    "/dev/ttys004\"; do shell script \"touch /tmp/blossom\" --",
    "/dev/ttys004\nend jump",
    "/dev/ttys004; open -a Calculator",
    "$(touch /tmp/blossom)",
    "dev/ttys004",
    "/dev/ttys004/../disk0",
    "/dev/ttys0041234567",
  ]

  @Test func terminalSelectsTheTabOfTheDeviceAndBringsTerminalForward() {
    let automation = Automation(.reached)
    let workspace = Workspace(running: ["com.apple.Terminal"])

    let outcome = runner(automation, workspace).run(
      TerminalJump(
        panes: [],
        destinations: [
          .terminalTab(.session("/dev/ttys004")),
          .application(bundleIdentifier: "com.apple.Terminal"),
        ]))

    #expect(outcome.reached == .terminalTab(.session("/dev/ttys004")))
    #expect(automation.runs == [.init(script: .terminal, arguments: ["/dev/ttys004"])])
    #expect(workspace.broughtForward == ["com.apple.Terminal"])
  }

  @Test func aRefusedAutomationFallsBackToTheApplicationAndIsReported() {
    let automation = Automation(.refused)
    let workspace = Workspace(running: ["com.googlecode.iterm2"])

    let outcome = runner(automation, workspace).run(
      TerminalJump(
        panes: [],
        destinations: [
          .itermSession(.session("/dev/ttys004"), uniqueIdentifier: "not an identifier"),
          .application(bundleIdentifier: "com.googlecode.iterm2"),
        ]))

    #expect(automation.runs == [.init(script: .iterm, arguments: ["/dev/ttys004", ""])])
    #expect(outcome.reached == .application(bundleIdentifier: "com.googlecode.iterm2"))
    #expect(outcome.refusedApplications == ["com.googlecode.iterm2"])
  }

  @Test func tmuxMovesTheClientOfItsSessionAndTheTabOfThatClientIsSelected() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let socket = try listeningSocket(in: folder)
    try fakeProgram("tmux", in: folder)
    let automation = Automation(.reached)
    let programs = Programs()

    let outcome = runner(
      automation, Workspace(running: ["com.googlecode.iterm2"]), programs: programs,
      folder: folder
    ).run(
      TerminalJump(
        panes: [.tmux(socket: socket, pane: "%3")],
        destinations: [.itermSession(.tmuxClient, uniqueIdentifier: nil)]))

    #expect(
      programs.runs == [
        ["tmux", "-S", socket, "display-message", "-p", "-t", "%3", "#{session_name}"],
        ["tmux", "-S", socket, "list-clients", "-F", "#{client_tty}\t#{client_session}"],
        ["tmux", "-S", socket, "switch-client", "-c", "/dev/ttys009", "-t", "%3"],
        ["tmux", "-S", socket, "select-window", "-t", "%3"],
        ["tmux", "-S", socket, "select-pane", "-t", "%3"],
      ])
    #expect(automation.runs == [.init(script: .iterm, arguments: ["/dev/ttys009", ""])])
    #expect(outcome.reached == .itermSession(.tmuxClient, uniqueIdentifier: nil))
  }

  @Test func zellijWeztermAndKittyAreAskedByArgumentsAndNeverThroughAShell() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let socket = try listeningSocket(in: folder)
    for name in ["zellij", "wezterm", "kitten"] {
      try fakeProgram(name, in: folder)
    }
    let programs = Programs()

    _ = runner(Automation(.missed), Workspace(running: []), programs: programs, folder: folder)
      .run(
        TerminalJump(
          panes: [
            .zellij(session: "quiet-river", pane: "2"),
            .wezterm(socket: socket, pane: "4"),
            .kitty(socket: socket, window: "1"),
          ],
          destinations: []))

    #expect(
      programs.runs == [
        ["zellij", "--session=quiet-river", "action", "focus-pane-id", "terminal_2"],
        ["wezterm", "cli", "activate-pane", "--pane-id", "4"],
        ["kitten", "@", "--to", "unix:\(socket)", "focus-window", "--match", "id:1"],
      ])
  }

  @Test(arguments: hostileValues)
  func aHostileDeviceReachesNoScript(device: String) {
    let automation = Automation(.reached)

    let outcome = runner(automation, Workspace(running: [])).run(
      TerminalJump(
        panes: [],
        destinations: [
          .terminalTab(.session(device)),
          .ghosttyTerminal(.session(device)),
          .itermSession(.session(device), uniqueIdentifier: nil),
          .folder(bundleIdentifier: "com.microsoft.VSCode", process: 4821, device: device),
        ]))

    #expect(automation.runs.isEmpty)
    #expect(outcome.reached == nil)
  }

  @Test(arguments: hostileValues + ["%3;kill-server", "-c", "1 --match all", "", "../2"])
  func aHostilePaneOrSessionStartsNoProgram(value: String) throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let socket = try listeningSocket(in: folder)
    for name in ["tmux", "zellij", "wezterm", "kitten"] {
      try fakeProgram(name, in: folder)
    }
    let programs = Programs()

    _ = runner(Automation(.missed), Workspace(running: []), programs: programs, folder: folder)
      .run(
        TerminalJump(
          panes: [
            .tmux(socket: socket, pane: value),
            .zellij(session: value, pane: "2"),
            .zellij(session: "quiet-river", pane: value),
            .wezterm(socket: nil, pane: value),
            .kitty(socket: socket, window: value),
            .tmux(socket: value, pane: "%3"),
            .kitty(socket: value, window: "1"),
            .wezterm(socket: value, pane: "4"),
          ],
          destinations: []))

    #expect(programs.runs.isEmpty)
  }

  @Test func aSocketMustBeAnAbsoluteSocketOfThisUser() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let socket = try listeningSocket(in: folder)
    let file = folder.appending(path: "file").path
    FileManager.default.createFile(atPath: file, contents: Data())

    #expect(TerminalValues.isOwnSocket(socket))
    #expect(!TerminalValues.isOwnSocket(file))
    #expect(!TerminalValues.isOwnSocket("/var/run/mDNSResponder"))
    #expect(!TerminalValues.isOwnSocket(String(socket.dropFirst())))
    #expect(!TerminalValues.isOwnSocket("\(folder.path)/../\(folder.lastPathComponent)/socket"))
    #expect(!TerminalValues.isOwnSocket("\(folder.path)/missing"))
  }

  @Test func theFolderOfAnEditorIsOpenedOnlyForTheAgentOnThatDevice() {
    let workspace = Workspace(running: ["com.microsoft.VSCode"])

    let outcome = runner(Automation(.missed), workspace).run(
      TerminalJump(
        panes: [],
        destinations: [
          .folder(bundleIdentifier: "com.microsoft.VSCode", process: 1, device: "/dev/ttys004"),
          .folder(bundleIdentifier: "com.microsoft.VSCode", process: 4821, device: "/dev/ttys004"),
        ]))

    #expect(workspace.opened == ["com.microsoft.VSCode /Users/you/blossom"])
    #expect(outcome.reached != nil)
  }

  @Test func aProcessThatDoesNotExistOrIsNotOursHasNoFolder() {
    #expect(ProcessFolder.of(99_999_999, controlledBy: "/dev/ttys004") == nil)
    #expect(ProcessFolder.of(1, controlledBy: "/dev/ttys004") == nil)
    #expect(ProcessFolder.of(-1, controlledBy: "/dev/ttys004") == nil)
    #expect(ProcessFolder.of(getpid(), controlledBy: "/dev/ttys004; ls") == nil)
  }

  @Test func theFirstRegularApplicationAboveTheAgentComesForward() {
    let workspace = Workspace(
      running: ["com.example.terminal"], applications: [611: "com.example.terminal"])

    let outcome = runner(Automation(.missed), workspace).run(
      TerminalJump(panes: [], destinations: [.applicationOfProcesses([99_999_999, 4790, 611])]))

    #expect(workspace.broughtForward == ["com.example.terminal"])
    #expect(outcome.reached == .applicationOfProcesses([99_999_999, 4790, 611]))
  }

  @Test func aProgramIsFoundOnlyWhereItIsTrusted() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    try fakeProgram("tmux", in: folder)
    try fakeProgram("zellij", in: folder)
    try FileManager.default.setAttributes(
      [.posixPermissions: 0o777], ofItemAtPath: folder.appending(path: "zellij").path)
    let finder = ProgramFinder(folders: [folder])

    #expect(finder.find("tmux")?.lastPathComponent == "tmux")
    #expect(finder.find("zellij") == nil)
    #expect(finder.find("../tmux") == nil)
    #expect(finder.find("wezterm") == nil)
  }

  private func runner(
    _ automation: Automation, _ workspace: Workspace, programs: Programs = Programs(),
    folder: URL? = nil
  ) -> TerminalJumpRunner {
    TerminalJumpRunner(
      automation: automation,
      programs: programs,
      finder: ProgramFinder(folders: folder.map { [$0] } ?? []),
      workspace: workspace,
      home: "/Users/you",
      temporaryFolder: "/tmp"
    )
  }

  private func temporaryFolder() throws -> URL {
    let folder = URL(fileURLWithPath: "/tmp", isDirectory: true)
      .appending(path: "blossom-jump-\(UUID().uuidString.prefix(8))")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    return folder.resolvingSymlinksInPath()
  }

  private func fakeProgram(_ name: String, in folder: URL) throws {
    let path = folder.appending(path: name).path
    #expect(FileManager.default.createFile(atPath: path, contents: Data("#!/bin/sh\n".utf8)))
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: path)
  }

  private func listeningSocket(in folder: URL) throws -> String {
    let path = folder.appending(path: "socket").path
    let descriptor = socket(AF_UNIX, SOCK_STREAM, 0)
    defer { close(descriptor) }
    var address = sockaddr_un()
    address.sun_family = sa_family_t(AF_UNIX)
    withUnsafeMutableBytes(of: &address.sun_path) { bytes in
      bytes.copyBytes(from: path.utf8.prefix(bytes.count - 1))
    }
    let bound = withUnsafePointer(to: &address) {
      $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
        bind(descriptor, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
      }
    }
    try #require(bound == 0)
    return path
  }
}
