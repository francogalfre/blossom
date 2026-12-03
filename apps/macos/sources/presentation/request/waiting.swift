import Bridge
import SwiftUI

struct RequestWaitingView: View {
  let agent: Tile
  let takesTab: Bool
  let showNext: () -> Void

  var body: some View {
    Button(action: showNext) {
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
    .keyboardShortcut(takesTab ? KeyboardShortcut(.tab, modifiers: []) : nil)
    .accessibilityLabel(Text("Show the request of \(agent.displayName)"))
    .overlay(alignment: .top) {
      HairlineView()
    }
  }
}
