import AppKit
import Bridge
import Carbon.HIToolbox
import Testing

@testable import Presentation

@MainActor
struct SteeringTests {
  private let session = "aurora-session"

  @Test func returnQueuesWhatWasTyped() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: true))

    _ = try #require(bench.editor)
    bench.type("Then commit")
    bench.press(kVK_Return, "\r")
    try await Task.sleep(for: .milliseconds(100))

    #expect(bench.sent == [.act(intent: .reply(sessionIdentifier: session, prompt: "Then commit"))])
  }

  @Test func commandReturnInterruptsWithWhatWasTypedAndNothingWhenTheFieldIsEmpty() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: true))

    bench.press(kVK_Return, "\r", holding: .command)
    try await Task.sleep(for: .milliseconds(100))
    #expect(bench.sent.isEmpty)

    bench.type("Skip the snapshots")
    bench.press(kVK_Return, "\r", holding: .command)
    try await Task.sleep(for: .milliseconds(100))

    #expect(
      bench.sent == [
        .act(intent: .cancel(sessionIdentifier: session)),
        .act(intent: .reply(sessionIdentifier: session, prompt: "Skip the snapshots")),
      ])
  }

  @Test func commandPeriodStopsOnlyOnASecondPress() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: true))

    bench.press(kVK_ANSI_Period, ".", holding: .command)
    try await Task.sleep(for: .milliseconds(100))
    #expect(bench.sent.isEmpty)

    bench.press(kVK_ANSI_Period, ".", holding: .command)
    try await Task.sleep(for: .milliseconds(100))
    #expect(bench.sent == [.act(intent: .cancel(sessionIdentifier: session))])
  }

  @Test func anAgentThatCannotCancelOffersNeitherStopNorInterrupt() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: true, canInterrupt: false))

    bench.type("Skip the snapshots")
    bench.press(kVK_ANSI_Period, ".", holding: .command)
    bench.press(kVK_ANSI_Period, ".", holding: .command)
    bench.press(kVK_Return, "\r", holding: .command)
    try await Task.sleep(for: .milliseconds(100))

    #expect(bench.sent.isEmpty)
  }

  @Test func aQueuedPromptIsRemovedByItsButton() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(
      ReplyBench.reply(isWorking: true, queued: ["Then update the changelog"]))
    let frame = try #require(bench.region?.frame)

    try await bench.clickDown(frame.width - ThemeSpacing.panelEdge - ThemeSizes.control / 2) {
      !bench.sent.isEmpty
    }

    #expect(
      bench.sent.first
        == .act(intent: .unqueue(sessionIdentifier: session, prompt: "Then update the changelog")))
  }

  @Test func aFullQueueSaysSoAndKeepsWhatWasTyped() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(
      ReplyBench.reply(isWorking: true, queued: Array(repeating: "Again", count: 8)))

    let height = bench.height
    bench.type("One more")
    bench.press(kVK_Return, "\r")
    try await Task.sleep(for: .milliseconds(900))

    #expect(bench.sent.isEmpty)
    #expect(bench.editor?.string == "One more")
    #expect(bench.height > height)
  }
}
