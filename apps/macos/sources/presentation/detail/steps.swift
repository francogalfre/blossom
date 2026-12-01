import SwiftUI

struct StepsView<Row: View>: View {
  let count: Int
  let currentIndex: Int?
  let limit: CGFloat
  @ViewBuilder let row: (Int) -> Row
  @State private var stepsHeight: CGFloat = 0

  var body: some View {
    ScrollViewReader { list in
      ScrollView {
        VStack(alignment: .leading, spacing: 0) {
          ForEach(0..<count, id: \.self) { index in
            row(index)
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
      .frame(height: min(stepsHeight, limit))
      .onChange(of: currentIndex, initial: true) { _, index in
        if let index {
          list.scrollTo(index)
        }
      }
      .onChange(of: stepsHeight) {
        if let currentIndex {
          list.scrollTo(currentIndex)
        }
      }
    }
  }
}
