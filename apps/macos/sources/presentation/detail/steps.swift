import Bridge
import SwiftUI

struct StepsView: View {
  let stages: [Stage]
  let current: CurrentStage?
  @State private var stepsHeight: CGFloat = 0

  var body: some View {
    ScrollViewReader { list in
      ScrollView {
        VStack(alignment: .leading, spacing: 0) {
          ForEach(Array(stages.enumerated()), id: \.offset) { index, stage in
            StageRowView(stage: stage, isCurrent: index == currentIndex)
              .id(index)
          }
        }
        .onGeometryChange(for: CGFloat.self) { geometry in
          geometry.size.height
        } action: { height in
          stepsHeight = height
        }
      }
      .scrollBounceBehavior(.basedOnSize)
      .frame(height: min(stepsHeight, ThemeSizes.detailStepsLimit))
      .onChange(of: currentIndex, initial: true) { _, index in
        if let index {
          list.scrollTo(index)
        }
      }
    }
  }

  private var currentIndex: Int? {
    current.map { Int($0.position) - 1 }
  }
}
