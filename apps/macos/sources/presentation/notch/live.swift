import Bridge
import SwiftUI

struct LiveView: View {
  let session: LiveSession
  let badge: Badge?
  let notchSize: CGSize
  let sideLimit: CGFloat

  var body: some View {
    SidesLayout(notchWidth: notchSize.width, sideLimit: sideLimit) {
      reportingItsExtent(
        HStack(spacing: ThemeSpacing.earItem) {
          TileView(tile: session.agent, size: .regular)
          if session.othersWorking > 0 {
            let count = Int(session.othersWorking)
            OverflowView(count: count, label: "\(count) more sessions working")
          }
        }
        .padding(.leading, ThemeSpacing.earTrailing)
        .padding(.trailing, ThemeSpacing.earLeading)
      )
      reportingItsExtent(
        HStack(spacing: ThemeSpacing.earItem) {
          measure
            .font(ThemeTypography.liveMeasure)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(1)
          if let badge {
            BadgeView(badge: badge)
          }
        }
        .padding(.leading, ThemeSpacing.earLeading)
        .padding(.trailing, ThemeSpacing.earTrailing)
      )
    }
    .frame(height: notchSize.height)
    .accessibilityElement(children: .combine)
    .accessibilityValue(Text(verbatim: session.spokenActivity ?? ""))
  }

  @ViewBuilder private var measure: some View {
    if let stage = session.stage {
      Text("\(Int(stage.position)) of \(Int(stage.count))")
        .rollingDigits(Double(stage.position))
        .accessibilityLabel(Text("Stage \(Int(stage.position)) of \(Int(stage.count))"))
    } else if let progress = session.progress {
      HStack(spacing: ThemeSpacing.earItem) {
        ProgressCountView(progress: progress)
        RingView(fraction: progress.fraction)
          .frame(width: ThemeSizes.liveRing, height: ThemeSizes.liveRing)
      }
    } else {
      ZStack(alignment: .trailing) {
        Text(verbatim: ElapsedView.widestBeforeAnHour)
          .hidden()
        ElapsedView(
          beginning: Date(epochMilliseconds: session.sinceEpochMilliseconds),
          rollsOnlyMinutes: true
        )
      }
    }
  }

  private func reportingItsExtent(_ side: some View) -> some View {
    side.background {
      GeometryReader { geometry in
        Color.clear.preference(key: LiveExtentKey.self, value: geometry.frame(in: .global))
      }
    }
  }
}
