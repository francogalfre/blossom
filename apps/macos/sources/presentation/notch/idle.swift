import Bridge
import SwiftUI

struct IdleView: View {
  let ear: Ear
  let transition: AnyTransition

  var body: some View {
    HStack(spacing: ThemeSpacing.earItem) {
      StackView(tiles: ear.tiles, transition: transition)
      if ear.overflowCount > 0 {
        OverflowView(count: Int(ear.overflowCount))
          .transition(transition)
      }
      if let badge = ear.badge {
        BadgeView(badge: badge)
          .transition(transition)
      }
    }
    .padding(.leading, ThemeSpacing.earLeading)
    .padding(.trailing, ThemeSpacing.earTrailing)
  }
}
