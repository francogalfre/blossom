import Bridge
import SwiftUI

struct IdleView: View {
  let ear: Ear
  let transition: AnyTransition
  let trailingPadding: CGFloat
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    HStack(spacing: ThemeSpacing.earItem) {
      StackView(tiles: ear.tiles, transition: transition)
      if ear.overflowCount > 0 {
        OverflowView(count: Int(ear.overflowCount))
          .transition(transition)
      }
      if let badge = ear.badge {
        BadgeView(badge: badge)
          .crossFading(
            at: [ear.tiles.count, Int(ear.overflowCount)],
            with: transition,
            reduceMotion: reduceMotion
          )
      }
    }
    .padding(.leading, ThemeSpacing.earLeading)
    .padding(.trailing, trailingPadding)
    .accessibilityElement(children: .combine)
  }
}
