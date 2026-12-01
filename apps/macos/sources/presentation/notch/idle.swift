import Bridge
import SwiftUI

struct IdleView: View {
  let ear: Ear

  var body: some View {
    HStack(spacing: ThemeSpacing.earItem) {
      StackView(tiles: ear.tiles)
      if ear.overflowCount > 0 {
        OverflowView(count: Int(ear.overflowCount))
      }
      if let badge = ear.badge {
        BadgeView(badge: badge)
      }
    }
    .padding(.leading, ThemeSpacing.earLeading)
    .padding(.trailing, ThemeSpacing.earTrailing)
  }
}
