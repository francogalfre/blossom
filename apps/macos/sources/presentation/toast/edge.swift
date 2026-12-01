import Bridge
import SwiftUI

struct ToastEdgeView: View {
  let toast: Toast

  var body: some View {
    HStack(spacing: ThemeSpacing.earItem) {
      TileView(tile: toast.agent, size: .regular)
      BadgeView(badge: toast.badge)
    }
    .padding(.trailing, ThemeSpacing.panelEdge)
    .accessibilityHidden(true)
  }
}
