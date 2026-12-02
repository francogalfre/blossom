import SwiftUI

struct SurfaceDepthView: View, @preconcurrency Animatable {
  let left: CGFloat
  let right: CGFloat
  var bottom: CGFloat
  var carvedDepth: CGFloat
  var radius: CGFloat
  let travel: EdgeTravel
  let notch: CGRect

  var animatableData: AnimatablePair<CGFloat, AnimatablePair<CGFloat, CGFloat>> {
    get { AnimatablePair(bottom, AnimatablePair(carvedDepth, radius)) }
    set {
      bottom = newValue.first
      carvedDepth = newValue.second.first
      radius = newValue.second.second
    }
  }

  var body: some View {
    let leading = min(left, notch.minX)
    let trailing = max(right, notch.maxX)

    ContourShape(
      radius: radius,
      notch: notch.size,
      notchLeading: notch.minX - leading,
      carvedDepth: carvedDepth
    )
    .fill(ThemeColors.notch)
    .frame(width: trailing - leading, height: max(travel.limit(bottom), notch.maxY))
    .offset(x: leading)
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    .transaction { transaction in
      transaction.animation = nil
    }
  }
}
