import Foundation

public struct TerminalJumpRunner: Sendable {
  public struct Outcome: Sendable, Equatable {
    public let reached: TerminalDestination?
    public let refusedApplications: [String]
  }

  private enum Reach {
    case reached
    case missed
    case refused(String)
  }

  private let automation: any TerminalAutomation
  private let workspace: any TerminalWorkspace
  private let panes: TerminalPanes

  public init(
    automation: any TerminalAutomation,
    programs: any ProgramRunning,
    finder: ProgramFinder,
    workspace: any TerminalWorkspace,
    home: String,
    temporaryFolder: String
  ) {
    self.automation = automation
    self.workspace = workspace
    panes = TerminalPanes(
      programs: programs, finder: finder, workspace: workspace, home: home,
      temporaryFolder: temporaryFolder)
  }

  public func run(_ jump: TerminalJump) -> Outcome {
    var clientDevice: String?
    for pane in jump.panes {
      if let device = panes.focus(pane) {
        clientDevice = device
      }
    }
    var refusedApplications: [String] = []
    for destination in jump.destinations {
      switch reach(destination, clientDevice: clientDevice) {
      case .reached:
        return Outcome(reached: destination, refusedApplications: refusedApplications)
      case .refused(let bundleIdentifier):
        refusedApplications.append(bundleIdentifier)
      case .missed:
        continue
      }
    }
    return Outcome(reached: nil, refusedApplications: refusedApplications)
  }

  private func reach(_ destination: TerminalDestination, clientDevice: String?) -> Reach {
    switch destination {
    case .terminalTab(let device):
      return script(.terminal, device: device, clientDevice: clientDevice) { [$0] }
    case .itermSession(let device, let uniqueIdentifier):
      let identifier =
        uniqueIdentifier.flatMap { TerminalValues.isItermIdentifier($0) ? $0 : nil } ?? ""
      return script(.iterm, device: device, clientDevice: clientDevice) { [$0, identifier] }
    case .ghosttyTerminal(let device):
      return script(.ghostty, device: device, clientDevice: clientDevice) { [$0] }
    case .folder(let bundleIdentifier, let process, let device):
      guard TerminalValues.isPseudoTerminal(device),
        let folder = workspace.folder(of: process, controlledBy: device)
      else { return .missed }
      return workspace.open(folder, with: bundleIdentifier) ? .reached : .missed
    case .application(let bundleIdentifier):
      return workspace.bringForward(bundleIdentifier) ? .reached : .missed
    case .applicationOfProcesses(let processes):
      let application = processes.lazy.compactMap { workspace.regularApplication(of: $0) }.first
      return application.map { workspace.bringForward($0) } == true ? .reached : .missed
    }
  }

  private func script(
    _ script: TerminalScript, device: TerminalDestination.Device, clientDevice: String?,
    arguments: (String) -> [String]
  ) -> Reach {
    let named: String? =
      switch device {
      case .session(let device): device
      case .tmuxClient: clientDevice
      }
    guard let named, TerminalValues.isPseudoTerminal(named) else { return .missed }
    switch automation.run(script, arguments: arguments(named)) {
    case .reached:
      _ = workspace.bringForward(script.bundleIdentifier)
      return .reached
    case .refused:
      return .refused(script.bundleIdentifier)
    case .missed:
      return .missed
    }
  }
}
