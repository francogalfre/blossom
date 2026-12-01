import Bridge
import SwiftUI

struct LiveView: View {
  let session: LiveSession
  let badge: Badge?
  let notchSize: CGSize
  let sideLimit: CGFloat

  var body: some View {
    SidesLayout(notchWidth: notchSize.width, sideLimit: sideLimit) {
      TileView(tile: session.agent, size: .regular)
        .padding(.leading, ThemeSpacing.earTrailing)
        .padding(.trailing, ThemeSpacing.earLeading)
      HStack(spacing: ThemeSpacing.earItem) {
        if let activity = session.activity {
          Text(verbatim: activity)
            .font(ThemeTypography.live)
            .foregroundStyle(ThemeColors.text)
            .lineLimit(1)
            .truncationMode(.tail)
        }
        measure
          .font(ThemeTypography.liveMeasure)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .fixedSize()
        if let badge {
          BadgeView(badge: badge)
        }
      }
      .padding(.leading, ThemeSpacing.earLeading)
      .padding(.trailing, ThemeSpacing.earTrailing)
    }
    .frame(height: notchSize.height)
    .accessibilityElement(children: .combine)
  }

  @ViewBuilder private var measure: some View {
    if let progress = session.progress {
      HStack(spacing: ThemeSpacing.earItem) {
        Text("\(Int(progress.completed)) / \(Int(progress.total))")
        RingView(fraction: fraction(of: progress))
          .frame(width: ThemeSizes.liveRing, height: ThemeSizes.liveRing)
      }
    } else {
      Text(Date(epochMilliseconds: session.sinceEpochMilliseconds), style: .timer)
    }
  }

  private func fraction(of progress: SessionProgress) -> Double {
    progress.total == 0 ? 0 : min(Double(progress.completed) / Double(progress.total), 1)
  }
}
