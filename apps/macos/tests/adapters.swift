import Bridge
import Foundation
import Testing

struct AdapterLifecycleTests {
  private static let configuration = #"""
    {
      "adapters": [
        {
          "command": "sh",
          "arguments": [
            "-c",
            "read -r initialize; printf '%s\\n' '{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"protocolVersion\":1,\"manifest\":{\"displayName\":\"Fake\",\"agents\":[]}}}'; while read -r line; do :; done"
          ]
        }
      ]
    }
    """#

  @Test(.timeLimit(.minutes(1)))
  func theCoreListsSwitchesAddsAndRemovesAdaptersAndKeepsTheList() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-adapters-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "configuration.json")
    try Data(Self.configuration.utf8).write(to: file)

    let core = try Core.start(
      configurationPath: file.path, applicationPath: folder.path, homePath: folder.path)
    defer { core.send(intent: .switchAdapter(adapterIdentifier: "1", isOn: false)) }
    var snapshots = core.snapshots().makeAsyncIterator()
    func adapters(when isReached: ([Adapter]) -> Bool) async -> [Adapter] {
      while let snapshot = await snapshots.next() {
        if isReached(snapshot.adapters) {
          return snapshot.adapters
        }
      }
      return []
    }

    let running = await adapters { $0.first?.activity == .idle }
    #expect(running.map(\.name) == ["Fake"])
    #expect(running.map(\.identifier) == ["1"])
    #expect(running.map(\.isOn) == [true])
    #expect(running.map(\.canBeRemoved) == [false])

    core.send(intent: .addAdapter(commandLine: "blossom-absent-adapter --flag"))
    let stopped = await adapters { $0.count == 2 && $0[1].activity != .starting }
    #expect(stopped.last?.activity == .stopped(reason: .commandNotFound))
    #expect(stopped.last?.name == "blossom-absent-adapter")
    #expect(stopped.last?.commandLine == "blossom-absent-adapter --flag")
    #expect(stopped.last?.isOn == true)

    core.send(intent: .removeAdapter(adapterIdentifier: "2"))
    core.send(intent: .switchAdapter(adapterIdentifier: "1", isOn: false))
    let off = await adapters { $0.count == 1 && $0[0].activity == .off }
    #expect(off.map(\.name) == ["Fake"])
    #expect(off.map(\.canBeRemoved) == [true])

    let restarted = try Core.start(
      configurationPath: file.path, applicationPath: folder.path, homePath: folder.path)
    var afterRestart = restarted.snapshots().makeAsyncIterator()
    let kept = await afterRestart.next()?.adapters
    #expect(kept?.map(\.activity) == [.off])
    #expect(kept?.map(\.name) == ["sh"])
  }
}
