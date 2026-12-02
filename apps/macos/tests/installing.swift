import Bridge
import Foundation
import Testing

@testable import Presentation

struct PluginsThroughTheCoreTests {
  private static let repository = URL(filePath: #filePath)
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .deletingLastPathComponent()

  @Test(.timeLimit(.minutes(5)))
  func theSampleIsAddedTurnedOffGrantedAndRemovedThroughTheCore() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-plugins-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let tally = folder.appending(path: "Tally.wasm")
    let probe = folder.appending(path: "Probe.wasm")
    try built(package: "blossom-tally", module: "blossom_tally.wasm").write(to: tally)
    try built(package: "blossom-probe", module: "blossom_probe.wasm").write(to: probe)
    let keyed = folder.appending(path: "Keyed.wasm")
    try built(package: "blossom-keyed", module: "blossom_keyed.wasm").write(to: keyed)
    let configuration = folder.appending(path: "configuration.json")

    let core = try Core.start(
      configurationPath: configuration.path, applicationPath: folder.path, homePath: folder.path)
    let picked = await PickedFile(path: tally.path)
    let model = await MainActor.run {
      SettingsModel(
        version: "0.1.0",
        send: { core.send(intent: $0) },
        record: { _ in },
        revealConfiguration: {},
        pickPlugin: { $0(picked.path) },
        keepCredential: { _, _, _ in },
        pickFolder: { _ in },
        copy: { _ in },
        checkUpdates: {}
      )
    }
    var snapshots = core.snapshots().makeAsyncIterator()
    func plugins(when isReached: ([Plugin]) -> Bool) async -> [Plugin] {
      while let snapshot = await snapshots.next() {
        if isReached(snapshot.plugins) {
          return snapshot.plugins
        }
      }
      return []
    }

    await model.addPlugin()
    let added = await plugins { $0.first?.isEnabled == true }
    #expect(added.map(\.identifier) == ["tally"])
    guard case .loaded(let description) = added.first?.status else {
      Issue.record("the sample did not load")
      return
    }
    #expect(description.tile.displayName == "Tally")
    #expect(added.first?.permissions == [])
    #expect(
      FileManager.default.fileExists(atPath: folder.appending(path: "plugins/tally.wasm").path))

    await model.switchPlugin(added[0], isOn: false)
    let off = await plugins { $0.first?.isEnabled == false }
    #expect(off.map(\.identifier) == ["tally"])

    await MainActor.run { picked.path = probe.path }
    await model.addPlugin()
    let asking = await plugins { $0.count == 2 }
    let probePlugin = try #require(asking.first { $0.identifier == "probe" })
    #expect(
      probePlugin.permissions == [
        PluginPermission(
          capability: .network, asked: ["127.0.0.1", "api.example.com"], granted: [],
          sends: ["api.example.com"]),
        PluginPermission(capability: .files, asked: ["~/granted"], granted: []),
      ]
    )

    await model.switchPermission(probePlugin.permissions[0], of: probePlugin, isOn: true)
    let granted = await plugins {
      $0.first { $0.identifier == "probe" }?.permissions.first?.granted
        == ["127.0.0.1", "api.example.com"]
    }
    #expect(granted.first { $0.identifier == "probe" }?.permissions.last?.granted == [])
    #expect(try String(contentsOf: configuration, encoding: .utf8).contains("127.0.0.1"))

    await model.switchPermission(probePlugin.permissions[0], of: probePlugin, isOn: false)
    _ = await plugins { $0.first { $0.identifier == "probe" }?.permissions.first?.granted == [] }
    #expect(try !String(contentsOf: configuration, encoding: .utf8).contains("127.0.0.1"))

    await MainActor.run { picked.path = keyed.path }
    await model.addPlugin()
    _ = await plugins { $0.count == 3 }
    let keeper = KeychainDouble()
    core.keepCredentialsIn(keeper: keeper)
    core.keepCredential(pluginIdentifier: "keyed", host: "api.example.com", secret: "s3cret-token")
    _ = await plugins {
      $0.first { $0.identifier == "keyed" }?.credentials.first?.isKept == true
    }
    #expect(keeper.kept == ["keyed api.example.com": "s3cret-token"])
    #expect(try !String(contentsOf: configuration, encoding: .utf8).contains("s3cret-token"))

    await model.removePlugin(try #require(asking.first { $0.identifier == "tally" }))
    let removed = await plugins { $0.map(\.identifier) == ["keyed", "probe"] }
    #expect(removed.map(\.identifier) == ["keyed", "probe"])
    #expect(
      !FileManager.default.fileExists(atPath: folder.appending(path: "plugins/tally.wasm").path))
  }

  private func built(package: String, module: String) throws -> Data {
    let target = Self.repository.appending(path: "target")
    let cargo = Process()
    cargo.executableURL = URL(filePath: "/usr/bin/env")
    cargo.arguments = [
      "cargo", "build", "--package", package, "--target", "wasm32-unknown-unknown", "--release",
      "--target-dir", target.path,
    ]
    cargo.currentDirectoryURL = Self.repository
    try cargo.run()
    cargo.waitUntilExit()
    try #require(cargo.terminationStatus == 0)
    return try Data(
      contentsOf: target.appending(path: "wasm32-unknown-unknown/release/\(module)")
    )
  }

}

private final class KeychainDouble: CredentialKeeper, @unchecked Sendable {
  private let lock = NSLock()
  private var secrets: [String: String] = [:]

  var kept: [String: String] {
    lock.withLock { secrets }
  }

  func read(account: String) -> String? {
    lock.withLock { secrets[account] }
  }

  func write(account: String, secret: String) -> Bool {
    lock.withLock { secrets[account] = secret }
    return true
  }

  func delete(account: String) {
    _ = lock.withLock { secrets.removeValue(forKey: account) }
  }
}

@MainActor
private final class PickedFile {
  var path: String

  init(path: String) {
    self.path = path
  }
}
