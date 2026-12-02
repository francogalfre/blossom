import Bridge
import SwiftUI

struct RequestPanelView: View {
  let model: NotchModel
  let request: PendingRequest
  let nextAgent: Tile?
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let transition = ThemeMotion.content(of: .request, reduceMotion: reduceMotion)

    VStack(spacing: 0) {
      VStack(spacing: ThemeSpacing.panelBlock) {
        VStack(spacing: ThemeSpacing.rowLine) {
          RequestHeaderView(request: request)
          RequestSourceView(source: request.source)
        }
        switch request.kind {
        case .permission(let description, let options, _):
          VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
            RequestDescriptionView(description: description) { content, visible, bottom in
              model.measureDescription(
                of: request,
                contentHeight: content,
                visibleHeight: visible,
                contentBottom: bottom
              )
            }
            RequestNotesView(
              description: description,
              asksToScroll: model.asksToScroll(request),
              heldBackApprovalCount: model.heldBackApprovalCount
            )
          }
          RequestAnswersView(
            options: options,
            hasBeenRead: model.letsKeysApprove(request)
          ) { option in
            model.answer(request, with: option.identifier)
          }
        case .question(let options, _):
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
