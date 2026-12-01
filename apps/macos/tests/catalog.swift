import Foundation
import Testing

struct LogoCatalogTests {
  private static let agents = [
    "claude", "gemini", "cursor", "copilot", "windsurf", "cline", "zed", "jetbrains", "replit",
    "opencode", "warp", "qwen", "mistral", "v0", "codex",
  ]
  private static let pipelines = [
    "actions", "gitlab", "circleci", "jenkins", "buildkite", "bitbucket", "travis", "teamcity",
    "drone", "argo", "vercel", "netlify", "cloudflare", "railway", "render", "codemagic", "bitrise",
    "fastlane", "xcode", "docker",
  ]

  @Test func theCatalogShipsTheLogosOfTheSpecificationAndNoOther() throws {
    let names = try Self.catalog().keys.sorted()

    #expect(names == (Self.agents + Self.pipelines).sorted())
  }

  @Test func everyLogoIsMadeOfTheCommandsAndNumbersOfAPath() throws {
    let pathCharacters = CharacterSet(charactersIn: "MmZzLlHhVvCcSsQqTtAa0123456789eE.,+- ")

    for (name, pathData) in try Self.catalog() {
      #expect(pathData.hasPrefix("M") || pathData.hasPrefix("m"), "\(name)")
      #expect(pathData.unicodeScalars.allSatisfy(pathCharacters.contains), "\(name)")
    }
  }

  private static func catalog() throws -> [String: String] {
    let resources = URL(filePath: #filePath)
      .deletingLastPathComponent()
      .deletingLastPathComponent()
      .appending(path: "resources/logos/catalog.json")
    return try JSONDecoder().decode([String: String].self, from: Data(contentsOf: resources))
  }
}
