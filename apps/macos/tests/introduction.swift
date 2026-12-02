import Bridge
import Foundation
import Testing

@testable import Platform

@MainActor
struct IntroductionTests {
  @MainActor
  private final class System {
    var calls: [String] = []
  }

  @Test(.timeLimit(.minutes(1)))
  func aNotchWithoutAConfigurationIntroducesItselfOnceAndOpensAtLoginOnlyWhenAccepted()
    async throws
  {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-introduction-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "configuration.json")
    let system = System()
    let loginItem = LoginItem(
      reconcilesAtLaunch: false,
      isRegistered: { false },
      register: { system.calls.append("register") },
      unregister: { system.calls.append("unregister") }
    )
    let core = try Core.start(configurationPath: file.path, applicationPath: folder.path)
    func introduction(when isReached: (Introduction?) -> Bool) async -> Introduction? {
      for await snapshot in core.snapshots() {
        loginItem.follow(snapshot.preferences.opensAtLogin)
        let shown = Self.introduction(of: snapshot)
        if isReached(shown) {
          return shown
        }
      }
      return nil
    }

    let welcome = await introduction { $0 != nil }
    #expect(welcome?.step == .welcome)
    #expect(welcome?.position == 1)
    #expect(welcome?.count == 3)
    #expect(FileManager.default.fileExists(atPath: file.path))

    core.send(intent: .continueIntroduction)
    let agents = await introduction { $0?.step == .agents }
    #expect(agents?.adapters.isEmpty == true)

    core.send(intent: .continueIntroduction)
    let login = await introduction { $0?.step == .login }
    #expect(login?.opensAtLogin == false)
    #expect(system.calls.isEmpty)

    core.send(intent: .changePreference(change: .opensAtLogin(opensAtLogin: true)))
    let accepted = await introduction { $0?.opensAtLogin == true }
    #expect(accepted?.step == .login)
    #expect(system.calls == ["register"])

    core.send(intent: .continueIntroduction)
    _ = await introduction { $0 == nil }

    let restarted = try await Self.firstSnapshot(
      of: Core.start(configurationPath: file.path, applicationPath: folder.path))
    #expect(restarted?.mode == .idle)
    #expect(restarted?.preferences.opensAtLogin == true)
    #expect(system.calls == ["register"])
  }

  @Test(.timeLimit(.minutes(1)))
  func anIntroductionThatIsClosedDoesNotComeBackAndAcceptsNothing() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-introduction-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "configuration.json")
    let core = try Core.start(configurationPath: file.path, applicationPath: folder.path)
    #expect(await Self.firstSnapshot(of: core).flatMap(Self.introduction) != nil)

    core.send(intent: .closeIntroduction)

    let closed = await Self.firstSnapshot(of: core)
    #expect(closed?.mode == .idle)
    #expect(closed?.preferences.opensAtLogin == false)
    let restarted = try await Self.firstSnapshot(
      of: Core.start(configurationPath: file.path, applicationPath: folder.path))
    #expect(restarted?.mode == .idle)
  }

  private static func firstSnapshot(of core: Core) async -> Snapshot? {
    for await snapshot in core.snapshots() {
      return snapshot
    }
    return nil
  }

  private static func introduction(of snapshot: Snapshot) -> Introduction? {
    guard case .panel(.introduction(let introduction)) = snapshot.mode else { return nil }
    return introduction
  }
}
