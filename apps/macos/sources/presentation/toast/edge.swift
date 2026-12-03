import Bridge
import SwiftUI

struct ToastEdgeView: View {
  let toast: Toast

  var body: some View {
    HStack(spacing: ThemeSpacing.earItem) {
      switch toast.content {
      case .session(let agent, let badge, _, _, _, _):
        TileView(tile: agent, size: .regular)
        BadgeView(badge: badge)
      case .alert(_, let tile, _, _):
        PluginTileView(tile: tile, size: .regular)
      case .limit(let agent, _):
        TileView(tile: agent, size: .regular)
        BadgeView(badge: .needsYou)
      case .automation:
        EmptyView()
      }
    }
    .padding(.trailing, ThemeSpacing.panelEdge)
    .accessibilityHidden(true)
  }
}
