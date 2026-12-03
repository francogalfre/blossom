import AppKit
import Bridge
import Carbon.HIToolbox
import Foundation
import Testing

@testable import Presentation

@MainActor
struct OwnershipTests {
  private static let adapter = #"""
    read -r initialize
    printf '%s\n' '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"manifest":{"displayName":"Fake","agents":[{"agentId":"aurora","displayName":"Aurora Code","colors":{"background":"#d97757","foreground":"#ffffff"},"capabilities":{"start":true,"prompt":true}}]}}}'
    printf '%s\n' '{"jsonrpc":"2.0","method":"session/started","params":{"sessionId":"watched","agentId":"aurora"}}'
    while read -r line; do
      printf '%s\n' "$line" >> "$1"
      case "$line" in
        *'"method":"session/new"'*)
          id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9]*\).*/\1/p')
          printf '%s\n' '{"jsonrpc":"2.0","method":"session/started","params":{"sessionId":"owned","agentId":"aurora"}}'
          printf '{"jsonrpc":"2.0","id":%s,"result":{"sessionId":"owned"}}\n' "$id" ;;
      esac
    done
    """#

  @Test(.timeLimit(.minutes(1)))
  func anAgentThatOnlyStartsOffersStopOnlyOnTheSessionBlossomStarted() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-ownership-\(UUID().uuidString)")
    let project = folder.appending(path: "project")
    try FileManager.default.createDirectory(at: project, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let received = folder.appending(path: "received")
    let configuration = folder.appending(path: "configuration.json")
    try JSONSerialization.data(withJSONObject: [
      "adapters": [
        [
          "command": "sh",
          "arguments": ["-c", Self.adapter, "sh", received.path],
          "acting": ["aurora"],
        ]
      ]
    ]).write(to: configuration)
    let core = try Core.start(
      configurationPath: configuration.path, applicationPath: folder.path, homePath: folder.path)
    defer { core.send(intent: .switchAdapter(adapterIdentifier: "1", isOn: false)) }
    var snapshots = core.snapshots().makeAsyncIterator()
    func hasReceived(_ line: String) -> Bool {
      (try? String(contentsOf: received, encoding: .utf8))?.contains(line) == true
    }

    var hasAnnounced = false
    while !hasAnnounced, let snapshot = await snapshots.next() {
      hasAnnounced = !snapshot.ear.tiles.isEmpty
    }
    core.send(
      intent: .act(
        intent: .start(
          agentIdentifier: "1/aurora", folder: project.path, approval: .askBeforeCommands,
          prompt: "Write the tests", worktreeName: "")))
    try await Eventually.wait { hasReceived(#""method":"session/prompt""#) }
    var replies: [String: ShownReply] = [:]
    for session in ["1/owned", "1/watched"] {
      core.send(intent: .closeReply)
      core.send(intent: .openPeek)
      core.send(intent: .openSession(sessionIdentifier: session))
      core.send(intent: .openReply(sessionIdentifier: session))
      while replies[session] == nil, let snapshot = await snapshots.next() {
        if case .panel(.reply(let reply)) = snapshot.mode, reply.detail.row.identifier == session {
          replies[session] = reply
        }
      }
    }

    let owned = try #require(replies["1/owned"])
    #expect(owned.isWorking && owned.canInterrupt)
    let ownedBench = try await bench(showing: owned)
    defer { ownedBench.panel.orderOut(nil) }
    ownedBench.type("Then commit")
    ownedBench.press(kVK_Return, "\r", holding: .command)
    ownedBench.press(kVK_ANSI_Period, ".", holding: .command)
    ownedBench.instant += ThemeMotion.stopConfirmation / 2
    ownedBench.press(kVK_ANSI_Period, ".", holding: .command)
    #expect(
      ownedBench.sent == [
        .act(intent: .cancel(sessionIdentifier: "1/owned")),
        .act(intent: .reply(sessionIdentifier: "1/owned", prompt: "Then commit")),
        .act(intent: .cancel(sessionIdentifier: "1/owned")),
      ])

    let watched = try #require(replies["1/watched"])
    #expect(watched.isWorking && watched.canReply && !watched.canInterrupt)
    let watchedBench = try await bench(showing: watched)
    defer { watchedBench.panel.orderOut(nil) }
    watchedBench.type("Then commit")
    watchedBench.press(kVK_ANSI_Period, ".", holding: .command)
    watchedBench.press(kVK_ANSI_Period, ".", holding: .command)
    watchedBench.press(kVK_Return, "\r", holding: .command)
    #expect(watchedBench.sent.isEmpty)
    #expect(watchedBench.editor?.string == "Then commit")

    core.send(intent: .act(intent: .cancel(sessionIdentifier: "1/watched")))
    core.send(intent: .act(intent: .cancel(sessionIdentifier: "1/owned")))
    try await Eventually.wait {
      hasReceived(#""method":"session/cancel","params":{"sessionId":"owned"}"#)
    }
    #expect(hasReceived(#""method":"session/cancel","params":{"sessionId":"owned"}"#))
    #expect(!hasReceived(#""method":"session/cancel","params":{"sessionId":"watched"}"#))
  }

  private func bench(showing reply: ShownReply) async throws -> ReplyBench {
    let bench = ReplyBench()
    let subject = "reply \(reply.detail.row.identifier)"
    try await bench.show(.panel(panel: .reply(reply: reply))) {
      $0.region?.subject == subject && $0.editor != nil
    }
    return bench
  }
}
