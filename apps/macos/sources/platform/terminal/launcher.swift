import Foundation

public struct ProgramLauncher: ProgramRunning {
  private final class Collected: @unchecked Sendable {
    var output = Data()
  }

  private let timeout: DispatchTimeInterval
  private let longestOutput: Int

  public init(timeout: DispatchTimeInterval, longestOutput: Int) {
    self.timeout = timeout
    self.longestOutput = longestOutput
  }

  public func run(_ program: URL, arguments: [String], environment: [String: String])
    -> ProgramResult?
  {
    let process = Process()
    let pipe = Pipe()
    let ended = DispatchSemaphore(value: 0)
    let read = DispatchSemaphore(value: 0)
    let collected = Collected()
    let longestOutput = longestOutput
    process.executableURL = program
    process.arguments = arguments
    process.environment = environment
    process.standardInput = FileHandle.nullDevice
    process.standardError = FileHandle.nullDevice
    process.standardOutput = pipe
    process.terminationHandler = { _ in ended.signal() }
    do {
      try process.run()
    } catch {
      return nil
    }
    let reading = pipe.fileHandleForReading
    DispatchQueue.global(qos: .userInitiated).async {
      collected.output = (try? reading.read(upToCount: longestOutput)) ?? Data()
      try? reading.close()
      read.signal()
    }
    guard ended.wait(timeout: .now() + timeout) == .success else {
      process.terminate()
      return nil
    }
    guard read.wait(timeout: .now() + timeout) == .success else { return nil }
    return ProgramResult(
      status: process.terminationStatus,
      output: String(decoding: collected.output, as: UTF8.self)
    )
  }
}
