import SwiftUI

struct SurfaceSpanView<Content: View>: View, @preconcurrency Animatable {
  var left: CGFloat
  var right: CGFloat
  let leading: EdgeTravel
  let trailing: EdgeTravel
  @ViewBuilder let content: (CGFloat, CGFloat) -> Content

  var animatableData: AnimatablePair<CGFloat, CGFloat> {
    get { AnimatablePair(left, right) }
    set {
      left = newValue.first
      right = newValue.second
    }
  }

  var body: some View {
    content(-leading.limit(-left), trailing.limit(right))
  }
}
