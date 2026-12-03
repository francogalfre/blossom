import Foundation
import Testing

@testable import Platform

struct ProgramLaunchTests {
  private static let hostileArguments = [
    "%3; touch injected",
    "$(touch injected)",
    "`touch injected`",
    "it's \"quoted\"",
    "line\nbreak",
    "-c",
  ]

  @Test func everyArgumentReachesTheProgramAsItIsAndNoShellRunsIt() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let program = try recordingProgram(in: folder)

    let result = ProgramLauncher(timeout: .seconds(5), longestOutput: 1024).run(
      program, arguments: Self.hostileArguments,
      environment: ["TMPDIR": folder.path, "PATH": "/usr/bin:/bin"])

    let recorded = try String(contentsOf: folder.appending(path: "argv"), encoding: .utf8)
    #expect(result == ProgramResult(status: 0, output: "ran\n"))
    #expect(recorded == Self.hostileArguments.map { "<\($0)>" }.joined(separator: "\n") + "\n")
    #expect(!FileManager.default.fileExists(atPath: folder.appending(path: "injected").path))
  }

  @Test func aProgramThatRunsTooLongIsStoppedAndItsOutputIsBounded() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let slow = try program("slow", "exec /bin/sleep 60", in: folder)
    let loud = try program("loud", "/usr/bin/yes blossom | /usr/bin/head -c 100000", in: folder)
    let impatient = ProgramLauncher(timeout: .milliseconds(500), longestOutput: 1024)
    let patient = ProgramLauncher(timeout: .seconds(30), longestOutput: 1024)

    let started = Date()
    #expect(impatient.run(slow, arguments: [], environment: [:]) == nil)
    #expect(Date().timeIntervalSince(started) < 30)
    #expect(patient.run(loud, arguments: [], environment: [:])?.output.utf8.count == 1024)
  }

  @Test func aMissingProgramIsNoResult() {
    let missing = URL(fileURLWithPath: "/nonexistent/blossom/tmux")

    #expect(
      ProgramLauncher(timeout: .seconds(1), longestOutput: 1024).run(
        missing, arguments: [], environment: [:]) == nil)
  }

  private func recordingProgram(in folder: URL) throws -> URL {
    try program(
      "recorder",
      """
      for argument in "$@"; do printf '<%s>\\n' "$argument" >> "$TMPDIR/argv"; done
      echo ran
      """,
      in: folder)
  }

  private func program(_ name: String, _ body: String, in folder: URL) throws -> URL {
    let program = folder.appending(path: name)
    try Data("#!/bin/sh\n\(body)\n".utf8).write(to: program)
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: program.path)
    return program
  }

  private func temporaryFolder() throws -> URL {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-launch-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    return folder
  }
}
