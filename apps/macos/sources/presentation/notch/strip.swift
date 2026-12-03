import Bridge
import SwiftUI

struct StripView: View {
  let model: NotchModel
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let toast = model.shownToast
    let side = model.shapeWidth.map { ($0 - model.notchSize.width) / 2 }

    if let live = model.shownLive {
      LiveView(
        session: live,
        badge: model.visibleEar?.badge,
        notchSize: model.notchSize,
        sideLimit: model.liveSideLimit
      )
      .transition(ThemeMotion.stripContent(reduceMotion: reduceMotion))
    } else {
      sides(toast: toast, side: side)
        .transition(ThemeMotion.stripContent(reduceMotion: reduceMotion))
    }
  }

  private func sides(toast: Toast?, side: CGFloat?) -> some View {
    let requestContent = ThemeMotion.content(of: .request, reduceMotion: reduceMotion)
    let toastContent = ThemeMotion.content(of: .toast, reduceMotion: reduceMotion)
    let isAPanel = model.form == .panel || model.form == .command
    let earContent =
      isAPanel ? requestContent : ThemeMotion.stripContent(reduceMotion: reduceMotion)

    return HStack(spacing: 0) {
      ZStack {
        if model.shownDetail != nil {
          Button {
            model.showSessions()
          } label: {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              Image(systemName: ThemeSymbols.back)
                .accessibilityHidden(true)
              Text("All sessions")
            }
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(1)
            .padding(.leading, ThemeSpacing.panelEdge)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
            .contentShape(Rectangle())
          }
          .buttonStyle(.plain)
          .transition(requestContent)
        } else if let caption {
          caption
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(1)
            .padding(.leading, ThemeSpacing.panelEdge)
            .frame(maxWidth: .infinity, alignment: .leading)
            .transition(requestContent)
        }
      }
      .frame(width: side)
      Spacer().frame(width: model.notchSize.width)
      ZStack(alignment: .leading) {
        if let toast {
          ToastEdgeView(toast: toast)
            .id(toast.arrival)
            .fixedSize()
            .frame(width: side, alignment: .trailing)
            .transition(
              .asymmetric(
                insertion: toastContent,
                removal: ThemeMotion.stripContent(reduceMotion: reduceMotion)
              )
            )
        } else if let chosen = model.shownIntroduction?.chosen, !chosen.isEmpty {
          StackView(tiles: chosen, transition: requestContent)
            .padding(.trailing, ThemeSpacing.panelEdge)
            .fixedSize()
            .frame(width: side, alignment: .trailing)
            .accessibilityHidden(true)
        } else if let ear = model.visibleEar {
          IdleView(
            ear: ear,
            transition: earContent,
            trailingPadding: isAPanel ? ThemeSpacing.panelEdge : ThemeSpacing.earTrailing
          )
          .fixedSize()
          .frame(width: side, alignment: isAPanel ? .trailing : .leading)
          .frame(maxWidth: model.form == .menu ? .infinity : nil, alignment: .leading)
          .crossFading(at: isAPanel, with: earContent, reduceMotion: reduceMotion)
        } else if let side {
          Spacer()
            .frame(width: side)
        }
      }
    }
    .frame(width: model.shapeWidth, alignment: .leading)
    .frame(height: model.notchSize.height)
  }

  private var caption: Text? {
    if let request = model.shownRequest {
      return Text("Request \(Int(request.position)) of \(Int(request.count))")
    }
    if let inbox = model.shownInbox {
      return Text("Needs you · \(inbox.rows.count)")
    }
    if let peek = model.shownPeek {
      return Self.caption(of: peek)
    }
    if let plugin = model.shownPluginPanel {
      return Text(verbatim: plugin.tile.displayName)
    }
    if let introduction = model.shownIntroduction {
      return Text(verbatim: IntroductionView.caption(of: introduction))
    }
    if model.shownCommandBar != nil {
      return Text("Command")
    }
    if model.shownNewSession != nil {
      return Text("New session")
    }
    return nil
  }

  static func caption(of peek: Peek) -> Text {
    guard case .projects(let projects, _) = peek.listing else {
      return Text("\(Int(peek.sessionCount)) sessions")
    }
    return Text("\(projects.filter { $0.name != .unknown }.count) projects")
  }
}
