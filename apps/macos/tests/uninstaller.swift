import Bridge
import Foundation
import Testing

@testable import Presentation

@MainActor
struct UninstallerTests {
  private static let hooks = """
    {"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "curl --unix-socket \\"$HOME/Library/Application Support/Blossom/claude/socket\\" http://localhost/"}]}]}}
    """

  @Test func itSaysWhatItRemovesAndRemovesItOnlyAfterYes() throws {
    let home = try temporaryHome()
    defer { try? FileManager.default.removeItem(at: home) }
    var written: [String] = []
    var effects: [String] = []
    let uninstaller = try uninstaller(
      home: home,
      answer: "yes",
      write: { written.append($0) },
      effects: { effects.append($0) }
    )

    #expect(uninstaller.run())

    let text = written.joined(separator: "\n")
    let folder = home.appending(path: "Library/Application Support/Blossom").path
    #expect(
      text.contains(
        "\(home.appending(path: ".claude/settings.json").path), the file of Claude Code"))
    #expect(text.contains("\(folder)/configuration.json"))
    #expect(text.contains("\(folder)/backups"))
    #expect(text.contains("\(folder), once nothing is left in it"))
    #expect(text.contains("Tokens of plugins in the Keychain: 2"))
    #expect(text.contains("/Applications/Blossom.app, moved to the Trash"))
    #expect(effects == ["tokens", "login", "trash"])
    #expect(!FileManager.default.fileExists(atPath: "\(folder)/configuration.json"))
    let settings = try String(
      contentsOf: home.appending(path: ".claude/settings.json"), encoding: .utf8)
    #expect(!settings.contains("Blossom"))
  }

  @Test func anyOtherAnswerRemovesNothing() throws {
    let home = try temporaryHome()
    defer { try? FileManager.default.removeItem(at: home) }
    var written: [String] = []
    var effects: [String] = []
    let uninstaller = try uninstaller(
      home: home,
      answer: "y",
      write: { written.append($0) },
      effects: { effects.append($0) }
    )

    #expect(!uninstaller.run())

    #expect(written.last == "Nothing was removed.")
    #expect(effects.isEmpty)
    let folder = home.appending(path: "Library/Application Support/Blossom")
    #expect(
      FileManager.default.fileExists(atPath: folder.appending(path: "configuration.json").path))
    let settings = try String(
      contentsOf: home.appending(path: ".claude/settings.json"), encoding: .utf8)
    #expect(settings == Self.hooks)
  }

  private func temporaryHome() throws -> URL {
    let home = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
    let folder = home.appending(path: "Library/Application Support/Blossom")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    try Data("{}".utf8).write(to: folder.appending(path: "configuration.json"))
    try FileManager.default.createDirectory(
      at: home.appending(path: ".claude"), withIntermediateDirectories: true)
    try Data(Self.hooks.utf8).write(to: home.appending(path: ".claude/settings.json"))
    return home
  }

  private func uninstaller(
    home: URL,
    answer: String,
    write: @escaping (String) -> Void,
    effects: @escaping (String) -> Void
  ) throws -> Uninstaller {
    let plan = try #require(
      planUninstallation(
        homePath: home.path,
        folderPath: home.appending(path: "Library/Application Support/Blossom").path,
        removesBackups: false
      ))
    return Uninstaller(
      plan: plan.summary(),
      carryOut: plan.carryOut,
      tokenCount: 2,
      isLoginItem: true,
      application: "/Applications/Blossom.app",
      write: write,
      read: { answer },
      forgetTokens: {
        effects("tokens")
        return true
      },
      leaveTheLoginItems: {
        effects("login")
        return true
      },
      trashTheApplication: {
        effects("trash")
        return true
      }
    )
  }
}
