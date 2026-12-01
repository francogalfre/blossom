import Bridge
import SwiftUI

struct RequestPanelView: View {
  let model: NotchModel
  let request: PendingRequest
  let nextAgent: Tile?
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let transition = ThemeMotion.requestContent(reduceMotion: reduceMotion)

    VStack(spacing: 0) {
      VStack(spacing: ThemeSpacing.panelBlock) {
        RequestHeaderView(agent: request.agent)
        CodeView(
          code: request.description,
          font: ThemeTypography.requestCode,
          tallest: ThemeSizes.requestCodeLimit
        )
        RequestAnswersView(options: request.options) { option in
          model.answer(request, with: option)
        }
      }
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      if let nextAgent {
        RequestWaitingView(agent: nextAgent) {
          model.showNextRequest(after: request)
        }
        .transition(transition)
      }
      RequestFooterView {
        model.putOff()
      }
      .crossFading(at: nextAgent != nil, with: transition, reduceMotion: reduceMotion)
    }
    .onAppear {
      SpokenAnnouncement.post(RequestHeaderView.title(of: request.agent), request.description)
    }
  }
}
