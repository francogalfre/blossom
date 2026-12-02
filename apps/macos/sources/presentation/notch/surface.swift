import SwiftUI

struct SurfaceView: View {
  let bounds: CGRect
  let notch: CGRect
  let radius: CGFloat
  let carvedDepth: CGFloat
  let kind: SurfaceKind
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var leftTravel = EdgeTravel(target: 0)
  @State private var rightTravel = EdgeTravel(target: 0)
  @State private var bottomTravel = EdgeTravel(target: 0)
  @State private var lastKind = SurfaceKind.ear

  var body: some View {
    let left = min(bounds.minX, notch.minX)
    let right = max(bounds.maxX, notch.maxX)
    let bottom = max(bounds.maxY, notch.maxY)
    let leading = leftTravel.heading(to: -left)
    let trailing = rightTravel.heading(to: right)
    let depth = bottomTravel.heading(to: bottom)
    let height = heightAnimation(isOutward: bottom >= bottomTravel.target)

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
      .animation(height, value: bottom)
    }
    .blendMode(.plusLighter)
    .crossFading(
      at: [left, right, bottom, radius, carvedDepth],
      with: ThemeMotion.crossFadeShape,
      reduceMotion: reduceMotion
    )
    .accessibilityHidden(true)
    .onChange(of: [leading, trailing, depth], initial: true) { _, travels in
      withTransaction(Transaction(animation: nil)) {
        leftTravel = travels[0]
        rightTravel = travels[1]
        bottomTravel = travels[2]
      }
    }
    .onChange(of: kind, initial: true) { _, kind in
      withTransaction(Transaction(animation: nil)) {
        lastKind = kind
      }
    }
  }

  private func heightAnimation(isOutward: Bool) -> Animation? {
    ThemeMotion.height(
      of: isOutward ? kind.arrival : lastKind.departure,
      reduceMotion: reduceMotion
    )
  }
}
