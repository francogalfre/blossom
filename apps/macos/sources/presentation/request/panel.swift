import Bridge
import SwiftUI

struct RequestPanelView: View {
  let model: NotchModel
  let request: PendingRequest
  let nextAgent: Tile?
  let returnsToTheInbox: Bool
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let transition = ThemeMotion.content(of: .request, reduceMotion: reduceMotion)
    let draft = model.draft(of: request)

    VStack(spacing: 0) {
      VStack(spacing: ThemeSpacing.panelBlock) {
        VStack(spacing: ThemeSpacing.rowLine) {
          RequestHeaderView(request: request, question: question)
          RequestSourceView(source: request.source)
        }
        switch request.kind {
        case .permission(let description, let options, let content):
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
          if let content {
            RequestContentView(content: content, scrollsWithKeys: !draft.isTyping)
          }
          if let noted = options.first(where: { $0.identifier == draft.notedOptionIdentifier }) {
            RequestNoteView(model: model, request: request, option: noted)
          } else {
            RequestAnswersView(
              options: options,
              hasBeenRead: model.letsKeysApprove(request)
            ) { option in
              model.answer(request, with: option)
            }
          }
        case .question(let questions):
          QuestionsView(model: model, request: request, questions: questions)
        }
      }
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      if let nextAgent {
        RequestWaitingView(agent: nextAgent, takesTab: !draft.isTyping) {
          model.showNextRequest(after: request)
        } openInbox: {
          model.openInbox()
        }
        .transition(transition)
      }
      RequestFooterView(
        scrolls: hasContent && !draft.isTyping,
        goesBack: goesBack(draft) || returnsToTheInbox
      ) {
        if goesBack(draft) {
          model.stepBack()
        } else {
          model.putOff()
        }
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

  private var question: AskedQuestion? {
    guard case .question(let questions) = request.kind else { return nil }
    return model.question(of: request, in: questions)
  }

  private var hasContent: Bool {
    guard case .permission(_, _, let content) = request.kind else { return false }
    return content != nil
  }

  private func goesBack(_ draft: AnswerDraft) -> Bool {
    draft.isTyping || !draft.answers.isEmpty
  }
}
