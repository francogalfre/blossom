import AppKit
import Bridge
import Carbon.HIToolbox
import Testing

@testable import Presentation

@MainActor
struct SteeringTests {
  private let session = "aurora-session"

  @Test func returnQueuesWhatWasTyped() async throws {
    let bench = try await steering(ReplyBench.reply(isWorking: true))
    defer { bench.panel.orderOut(nil) }

    bench.type("Then commit")
    bench.press(kVK_Return, "\r")

    #expect(bench.sent == [.act(intent: .reply(sessionIdentifier: session, prompt: "Then commit"))])
  }

  @Test func commandReturnInterruptsWithWhatWasTypedAndNothingWhenTheFieldIsEmpty() async throws {
    let bench = try await steering(ReplyBench.reply(isWorking: true))
    defer { bench.panel.orderOut(nil) }

    bench.press(kVK_Return, "\r", holding: .command)
    #expect(bench.sent.isEmpty)

    bench.type("Skip the snapshots")
    bench.press(kVK_Return, "\r", holding: .command)

    #expect(
      bench.sent == [
        .act(intent: .cancel(sessionIdentifier: session)),
        .act(intent: .reply(sessionIdentifier: session, prompt: "Skip the snapshots")),
      ])
  }

  @Test func commandPeriodStopsOnlyOnASecondPressWithinThreeSeconds() async throws {
    let bench = try await steering(ReplyBench.reply(isWorking: true))
    defer { bench.panel.orderOut(nil) }

    bench.press(kVK_ANSI_Period, ".", holding: .command)
    #expect(bench.sent.isEmpty)
    bench.instant += ThemeMotion.stopConfirmation
    bench.press(kVK_ANSI_Period, ".", holding: .command)
    #expect(bench.sent.isEmpty)

    bench.instant += ThemeMotion.stopConfirmation / 2
    bench.press(kVK_ANSI_Period, ".", holding: .command)
    #expect(bench.sent == [.act(intent: .cancel(sessionIdentifier: session))])
  }

  @Test func anAgentThatCannotCancelOffersNeitherStopNorInterrupt() async throws {
    let bench = try await steering(ReplyBench.reply(isWorking: true, canInterrupt: false))
    defer { bench.panel.orderOut(nil) }

    bench.type("Skip the snapshots")
    bench.press(kVK_ANSI_Period, ".", holding: .command)
    bench.press(kVK_ANSI_Period, ".", holding: .command)
    bench.press(kVK_Return, "\r", holding: .command)

    #expect(bench.sent.isEmpty)
    #expect(bench.editor?.string == "Skip the snapshots")
  }

  @Test func aQueuedPromptIsRemovedByItsButton() async throws {
    let bench = try await steering(
      ReplyBench.reply(isWorking: true, queued: ["Then update the changelog"]))
    defer { bench.panel.orderOut(nil) }
    let field = try #require(bench.field)

    try await Eventually.click(
      in: bench.panel, within: { bench.region?.frame },
      along: { Eventually.down($0.maxX - ThemeSpacing.panelEdge - ThemeSizes.control / 2, of: $0) },
      avoiding: { field },
      until: { !bench.sent.isEmpty }
    )

    #expect(
      bench.sent.first
        == .act(intent: .unqueue(sessionIdentifier: session, prompt: "Then update the changelog")))
  }

  @Test func aFullQueueSaysSoAndKeepsWhatWasTyped() async throws {
    let bench = try await steering(
      ReplyBench.reply(isWorking: true, queued: Array(repeating: "Again", count: 8)))
    defer { bench.panel.orderOut(nil) }

    let height = bench.height
    bench.type("One more")
    bench.press(kVK_Return, "\r")
    #expect(bench.sent.isEmpty)

    try await Eventually.wait { bench.height > height }
    #expect(bench.height > height)
    #expect(bench.editor?.string == "One more")
    #expect(bench.sent.isEmpty)
  }

  private func steering(_ mode: Mode) async throws -> ReplyBench {
    let bench = ReplyBench()
    try await bench.show(mode) { $0.showsTheReply() }
    _ = try #require(bench.editor)
    return bench
  }
}
