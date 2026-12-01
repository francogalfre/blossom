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
        VStack(spacing: ThemeSpacing.rowLine) {
          RequestHeaderView(request: request)
          RequestSourceView(source: request.source)
        }
        switch request.kind {
        case .permission(let options):
          CodeView(
            code: request.description,
            font: ThemeTypography.requestCode,
            tallest: ThemeSizes.requestCodeLimit
          )
          RequestAnswersView(options: options) { option in
            model.answer(request, with: option.identifier)
          }
        case .question(let options):
          QuestionOptionsView(options: options) { option in
            model.answer(request, with: option.identifier)
          }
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
      SpokenAnnouncement.post(Self.heading(of: request), request.description)
    }
  }

  static func heading(of request: PendingRequest) -> String {
    SpokenAnnouncement.sentence(
      RequestHeaderView.title(of: request),
      RequestSourceView.sentence(of: request.source)
    )
  }
}
