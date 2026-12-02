import Bridge
import SwiftUI

struct StatusIconView: View {
  let badge: Badge?
  let fraction: Double?

  var body: some View {
    icon
      .frame(width: ThemeSizes.statusIcon, height: ThemeSizes.statusIcon)
      .accessibilityElement()
      .accessibilityLabel(label)
  }

  @ViewBuilder private var icon: some View {
    switch badge {
    case nil:
      workingRing
    case .needsYou:
      Circle()
        .fill(ThemeColors.needsYou)
        .frame(width: ThemeSizes.statusDot, height: ThemeSizes.statusDot)
    case .done:
      StatusStrokeShape(strokes: ThemeShapes.check)
        .stroke(ThemeColors.done, style: ThemeShapes.statusStroke)
    case .failed:
      StatusStrokeShape(strokes: ThemeShapes.cross)
        .stroke(ThemeColors.failed, style: ThemeShapes.statusStroke)
    }
  }

  @ViewBuilder private var workingRing: some View {
    if let fraction {
      ZStack {
        Circle()
          .stroke(ThemeColors.statusTrack, lineWidth: ThemeSizes.statusStroke)
        Circle()
          .trim(from: 0, to: fraction)
          .stroke(ThemeColors.text, style: ThemeShapes.statusStroke)
          .rotationEffect(ThemeShapes.twelveOClock)
      }
      .padding(ThemeSizes.statusStroke / 2)
      .breathing()
    } else {
      SpinnerView()
    }
  }

  static func words(of badge: Badge?) -> String {
    switch badge {
    case nil: String(localized: "Working")
    case .needsYou: String(localized: "Needs you")
    case .done: String(localized: "Done")
    case .failed: String(localized: "Failed")
    }
  }

  private var label: Text {
    Text(verbatim: Self.words(of: badge))
  }
}
