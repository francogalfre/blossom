import AppKit
import Bridge
import Testing

@testable import Presentation

@MainActor
struct OfferingTests {
  @Test(arguments: [true, false])
  func aDoneToastTakesTheClickThatOpensTheReplyOnlyWhenTheCoreOffersIt(offersAReply: Bool)
    async throws
  {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(.toast(toast: toast(offersAReply: offersAReply)))

    #expect((bench.region != nil) == offersAReply)
    #expect(bench.region?.canTakeKeys != true)
    #expect(bench.region?.takesTheKeyboard != true)
    if let frame = bench.region?.frame {
      bench.click(at: CGPoint(x: frame.midX, y: bench.canvas.height - frame.midY))
      try await Task.sleep(for: .milliseconds(100))
    }

    #expect(bench.sent == (offersAReply ? [.openReply(sessionIdentifier: "aurora-session")] : []))
  }

  @Test(arguments: [true, false])
  func theDetailOffersTheReplyOnlyWhenTheCoreSaysItCan(canReply: Bool) async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(.panel(panel: .detail(detail: detail(canReply: canReply))))
    let frame = try #require(bench.region?.frame)
    bench.panel.interact(
      within: frame, canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: false, showing: nil)
    bench.panel.interact(
      within: frame, canTakeKeys: true, takesTheKeyboard: false, hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: false, showing: "aurora-session")

    let footer =
      bench.canvas.height - frame.maxY + ThemeSpacing.footerBottom + ThemeSizes.keycap / 2
    var column = frame.maxX - ThemeSpacing.panelEdge
    while column > frame.midX, bench.sent.isEmpty {
      bench.click(at: CGPoint(x: column, y: footer))
      try await Task.sleep(for: .milliseconds(20))
      column -= 4
    }

    #expect(
      bench.sent.first
        == (canReply ? .openReply(sessionIdentifier: "aurora-session") : .showSessions)
    )
  }

  private func toast(offersAReply: Bool) -> Toast {
    Toast(
      identifier: 1,
      arrival: 1,
      holdMilliseconds: 60_000,
      isHeld: true,
      content: .session(
        agent: ReplyBench.tile, badge: .done, line: nil, stage: nil, isRun: false,
        workedSeconds: 720),
      replySessionIdentifier: offersAReply ? "aurora-session" : nil
    )
  }

  private func detail(canReply: Bool) -> SessionDetail {
    guard case .panel(.reply(let reply)) = ReplyBench.reply(isWorking: false) else {
      preconditionFailure("a reply panel was expected")
    }
    var detail = reply.detail
    detail.canReply = canReply
    detail.canBeDismissed = false
    return detail
  }
}
