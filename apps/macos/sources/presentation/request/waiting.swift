import Bridge
import SwiftUI

struct RequestWaitingView: View {
  let agent: Tile
  let takesTab: Bool
  let showNext: () -> Void
  let openInbox: () -> Void

  var body: some View {
    Button(action: openInbox) {
      HStack(spacing: ThemeSpacing.waitingItem) {
        TileView(tile: agent, size: .regular)
          .accessibilityHidden(true)
        Text("\(agent.displayName) is also waiting")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
        Spacer(minLength: 0)
        KeycapView(key: "Tab", isOnPrimary: false)
      }
      .padding(.horizontal, ThemeSpacing.panelEdge)
      .frame(height: ThemeSizes.waitingRow)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityLabel(Text("Show what needs you"))
    .accessibilityAction(named: Text("Show the request of \(agent.displayName)"), showNext)
    .background {
      Button("Show the request of \(agent.displayName)", action: showNext)
        .keyboardShortcut(takesTab ? KeyboardShortcut(.tab, modifiers: []) : nil)
        .buttonStyle(.plain)
        .opacity(ThemeOpacity.hidden)
        .accessibilityHidden(true)
    }
    .overlay(alignment: .top) {
      HairlineView()
    }
  }
}
