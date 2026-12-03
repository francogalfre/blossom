import Bridge
import Foundation
import Platform

final class TerminalJumps: TerminalJumper {
  private static let timeout = DispatchTimeInterval.seconds(3)
  private static let longestOutput = 64 * 1024

  private let runner: TerminalJumpRunner
  private let report: @Sendable (Signal) -> Void
  private let queue = DispatchQueue(label: "dev.blossom.terminal.jumps")

  init(report: @escaping @Sendable (Signal) -> Void) {
    let home = FileManager.default.homeDirectoryForCurrentUser
    runner = TerminalJumpRunner(
      automation: AppleScriptAutomation(),
      programs: ProgramLauncher(timeout: Self.timeout, longestOutput: Self.longestOutput),
      finder: .usual(home: home),
      workspace: SystemTerminalWorkspace(),
      home: home.path,
      temporaryFolder: NSTemporaryDirectory()
    )
    self.report = report
  }

  func jump(plan: JumpPlan) {
    let jump = TerminalJump(
      panes: plan.steps.map(Self.pane), destinations: plan.targets.map(Self.destination))
    queue.async { [runner, report] in
      for bundleIdentifier in runner.run(jump).refusedApplications {
        report(.automationRefused(bundleIdentifier: bundleIdentifier))
      }
    }
  }

  private static func pane(_ step: PaneStep) -> TerminalPane {
    switch step {
    case .tmux(let socket, let pane): .tmux(socket: socket, pane: pane)
    case .zellij(let session, let pane): .zellij(session: session, pane: pane)
    case .wezterm(let socket, let pane): .wezterm(socket: socket, pane: pane)
    case .kitty(let socket, let window): .kitty(socket: socket, window: window)
    }
  }

  private static func destination(_ target: JumpTarget) -> TerminalDestination {
    switch target {
    case .terminalTab(let device): .terminalTab(Self.device(device))
    case .itermSession(let device, let uniqueIdentifier):
      .itermSession(Self.device(device), uniqueIdentifier: uniqueIdentifier)
    case .ghosttyTerminal(let device): .ghosttyTerminal(Self.device(device))
    case .folder(let bundleIdentifier, let process, let device):
      .folder(
        bundleIdentifier: bundleIdentifier, process: Int32(clamping: process), device: device)
    case .application(let bundleIdentifier): .application(bundleIdentifier: bundleIdentifier)
    case .applicationOfProcesses(let processes):
      .applicationOfProcesses(processes.map { Int32(clamping: $0) })
    }
  }

  private static func device(_ device: JumpDevice) -> TerminalDestination.Device {
    switch device {
    case .session(let device): .session(device)
    case .tmuxClient: .tmuxClient
    }
  }
}
