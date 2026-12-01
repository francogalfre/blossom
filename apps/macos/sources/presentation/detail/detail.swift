import Bridge
import SwiftUI

struct DetailView: View {
  let model: NotchModel
  let detail: SessionDetail
  @Environment(\.openURL) private var openURL

  var body: some View {
    VStack(spacing: 0) {
      VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
        header
        if let reason = detail.row.reason {
          Text(verbatim: reason)
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(ThemeSizes.detailReasonLineLimit)
            .fixedSize(horizontal: false, vertical: true)
        }
        if !detail.row.stages.isEmpty {
          StepsView(stages: detail.row.stages, current: detail.row.stage)
        }
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      FooterHintView(hint: "Opened from a row in peek") {
        Button {
          model.showSessions()
        } label: {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            KeycapView(key: "←", isOnPrimary: false)
            Text("back")
          }
          .contentShape(Rectangle())
        }
        .keyboardShortcut(.leftArrow, modifiers: [])
        if detail.canBeDismissed {
          Button {
            model.dismiss(detail)
          } label: {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              KeycapView(key: "⌫", isOnPrimary: false)
              Text("dismiss")
            }
            .contentShape(Rectangle())
          }
          .keyboardShortcut(.delete, modifiers: [])
        }
        if let webAddress {
          Button {
            openURL(webAddress)
          } label: {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              KeycapView(key: "↩", isOnPrimary: false)
              Text("open")
            }
            .contentShape(Rectangle())
          }
          .keyboardShortcut(.return, modifiers: [])
          .accessibilityLabel(Text("Open in the browser"))
        }
      }
      .buttonStyle(.plain)
    }
  }

  private var webAddress: URL? {
    detail.webAddress.flatMap(URL.init(string:))
  }

  private var header: some View {
    HStack(spacing: ThemeSpacing.headerItem) {
      TileView(tile: detail.agent, size: .header)
        .accessibilityHidden(true)
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        detail.row.displayTitle
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.text)
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          Text(verbatim: detail.agent.displayName)
          Text("·")
          status
        }
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
      }
      .lineLimit(1)
      Spacer(minLength: ThemeSpacing.headerItem)
      if detail.row.badge == nil {
        Text(detail.row.statusBeginning, style: .timer)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isHeader)
  }

  private var status: Text {
    switch detail.row.badge {
    case nil: Text("Working")
    case .needsYou: Text("Needs you")
    case .done: Text("Done")
    case .failed: Text("Failed")
    }
  }
}
