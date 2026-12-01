import Bridge
import SwiftUI

struct RequestPanelView: View {
  let model: NotchModel
  let request: PendingRequest
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let transition = ThemeMotion.requestContent(reduceMotion: reduceMotion)

    VStack(spacing: 0) {
      VStack(spacing: ThemeSpacing.panelBlock) {
        RequestHeaderView(agent: request.agent)
        CodeView(code: request.description)
        RequestAnswersView(options: request.options) { option in
          model.answer(request, with: option)
        }
      }
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      if let nextRequest = model.nextRequest {
        RequestWaitingView(agent: nextRequest.agent) {
          model.showNextRequest()
        }
        .transition(transition)
      }
      RequestFooterView {
        model.putOff()
      }
      .crossFading(at: model.nextRequest != nil, with: transition, reduceMotion: reduceMotion)
    }
  }
}
