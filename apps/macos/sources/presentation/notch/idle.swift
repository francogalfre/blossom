import Bridge
import SwiftUI

struct IdleView: View {
  let ear: Ear

  var body: some View {
    HStack(spacing: ThemeSpacing.earItem) {
      StackView(tiles: ear.tiles)
      if let badge = ear.badge {
        BadgeView(badge: badge)
      }
    }
    .padding(.horizontal, ThemeSpacing.earEdge)
  }
}
