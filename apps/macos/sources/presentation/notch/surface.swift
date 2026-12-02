import SwiftUI

struct SurfaceView: View {
  let bounds: CGRect
  let notch: CGRect
  let radius: CGFloat
  let carvedDepth: CGFloat
  let kind: SurfaceKind
  let crossFade: AnyTransition
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var leftTravel = EdgeTravel(target: 0)
  @State private var rightTravel = EdgeTravel(target: 0)
  @State private var bottomTravel = EdgeTravel(target: 0)
  @State private var lastKind = SurfaceKind.ear

  var body: some View {
    let left = min(bounds.minX, notch.minX)
    let right = max(bounds.maxX, notch.maxX)
    let bottom = max(bounds.maxY, notch.maxY)
    let leading = Self.travel(leftTravel, to: -left)
    let trailing = Self.travel(rightTravel, to: right)
    let depth = Self.travel(bottomTravel, to: bottom)

    SurfaceSpanView(left: left, right: right, leading: leading, trailing: trailing) {
      left,
      right in
      SurfaceDepthView(
        left: left,
        right: right,
        bottom: bottom,
        carvedDepth: carvedDepth,
        radius: radius,
        travel: depth,
        notch: notch
      )
      .animation(heightAnimation(isOutward: depth.isOutward), value: bottom)
    }
    .crossFading(
      at: [left, right, bottom, radius, carvedDepth],
      with: crossFade,
      reduceMotion: reduceMotion
    )
    .accessibilityHidden(true)
    .onChange(of: [leading, trailing, depth]) { _, travels in
      withTransaction(Transaction(animation: nil)) {
        leftTravel = travels[0]
        rightTravel = travels[1]
        bottomTravel = travels[2]
      }
    }
    .onChange(of: kind) { _, kind in
      lastKind = kind
    }
  }

  private static func travel(_ travel: EdgeTravel, to target: CGFloat) -> EdgeTravel {
    travel.target == target ? travel : travel.heading(to: target)
  }

  private func heightAnimation(isOutward: Bool) -> Animation? {
    ThemeMotion.height(
      of: isOutward ? kind.arrival : lastKind.departure,
      reduceMotion: reduceMotion
    )
  }
}

private struct SurfaceSpanView<Content: View>: View, @preconcurrency Animatable {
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

private struct SurfaceDepthView: View, @preconcurrency Animatable {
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

    ContourShape(radius: radius, notch: notch.size, carvedDepth: carvedDepth)
      .fill(ThemeColors.notch)
      .frame(width: trailing - leading, height: max(travel.limit(bottom), notch.maxY))
      .offset(x: leading)
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }
}
