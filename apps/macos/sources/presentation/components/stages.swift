import Bridge
import SwiftUI

struct StageBarView: View {
  let stages: [Stage]
  let stage: CurrentStage?

  var body: some View {
    Canvas { context, size in
      let scale = Self.scale(count: stages.count, width: size.width)
      let segmentWidth = ThemeSizes.stageSegment.width * scale
      let step = segmentWidth + ThemeSpacing.stageSegment * scale
      for (index, stage) in stages.enumerated() {
        let segment = CGRect(
          x: CGFloat(index) * step,
          y: 0,
          width: segmentWidth,
          height: size.height
        )
        let radius = min(ThemeRadii.stageSegment, segment.width / 2, segment.height / 2)
        context.fill(
          Path(roundedRect: segment, cornerRadius: radius, style: .continuous),
          with: .color(Self.color(of: stage.status))
        )
      }
    }
    .frame(maxWidth: Self.naturalWidth(count: stages.count))
    .frame(height: ThemeSizes.stageSegment.height)
    .accessibilityElement()
    .accessibilityLabel(label)
  }

  static func naturalWidth(count: Int) -> CGFloat {
    guard count > 0 else { return 0 }
    return CGFloat(count) * ThemeSizes.stageSegment.width
      + CGFloat(count - 1) * ThemeSpacing.stageSegment
  }

  static func scale(count: Int, width: CGFloat) -> CGFloat {
    let natural = naturalWidth(count: count)
    guard natural > 0 else { return 1 }
    return min(1, max(0, width) / natural)
  }

  private static func color(of status: StageStatus) -> Color {
    switch status {
    case .completed, .failed: ThemeColors.stageFinished
    case .working: ThemeColors.stageWorking
    case .pending, .skipped: ThemeColors.stageWaiting
    }
  }

  private var label: Text {
    guard let stage else { return Text("\(stages.count) stages") }
    return Text("Stage \(Int(stage.position)) of \(Int(stage.count))")
  }
}
