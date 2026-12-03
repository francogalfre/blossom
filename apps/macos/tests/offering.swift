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
    try await bench.show(.toast(toast: toast(offersAReply: offersAReply))) {
      offersAReply ? $0.region?.frame.width == ThemeSizes.toastWidth : $0.region == nil
    }

    #expect((bench.region != nil) == offersAReply)
    #expect(bench.region?.canTakeKeys != true)
    #expect(bench.region?.takesTheKeyboard != true)
    if offersAReply {
      try await Eventually.click(
        in: bench.panel, within: { bench.region?.frame },
        along: { [CGPoint(x: $0.midX, y: $0.midY)] },
        until: { !bench.sent.isEmpty }
      )
    }

    #expect(bench.sent == (offersAReply ? [.openReply(sessionIdentifier: "aurora-session")] : []))
  }

  @Test(arguments: [true, false])
  func theDetailOffersTheReplyOnlyWhenTheCoreSaysItCan(canReply: Bool) async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(.panel(panel: .detail(detail: detail(canReply: canReply)))) {
      $0.region?.subject == "aurora-session"
    }
    let frame = try #require(bench.region?.frame)
    bench.panel.interact(
      within: frame, canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: false, showing: nil)
    bench.panel.interact(
      within: frame, canTakeKeys: true, takesTheKeyboard: false, hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: false, showing: "aurora-session")

    try await Eventually.click(
      in: bench.panel, within: { bench.region?.frame },
      along: { frame in
        Eventually.leftward(
          frame.maxY - ThemeSpacing.footerBottom - ThemeSizes.keycap / 2, of: frame
        ).filter { frame.midX < $0.x && $0.x < frame.maxX - ThemeSpacing.panelEdge }
      },
      until: { !bench.sent.isEmpty }
    )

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
