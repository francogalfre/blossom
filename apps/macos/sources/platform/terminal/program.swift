import Foundation

public protocol ProgramRunning: Sendable {
  func run(_ program: URL, arguments: [String], environment: [String: String]) -> ProgramResult?
}

public struct ProgramResult: Sendable, Equatable {
  let status: Int32
  let output: String

  public init(status: Int32, output: String) {
    self.status = status
    self.output = output
  }

  var hasSucceeded: Bool { status == 0 }
}
