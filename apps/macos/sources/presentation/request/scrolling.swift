import SwiftUI

struct ContentScrollView<Row: View>: View {
  let rowCount: Int
  let label: String
  let scrollsWithKeys: Bool
  @ViewBuilder let row: (Int) -> Row
  @State private var tallest: CGFloat = 0
  @State private var topRow: Int?

  var body: some View {
    ScrollView {
      LazyVStack(alignment: .leading, spacing: 0) {
        ForEach(0..<rowCount, id: \.self) { index in
          row(index)
        }
      }
      .scrollTargetLayout()
      .padding(.vertical, ThemeSpacing.listVertical)
      .onGeometryChange(for: CGFloat.self) { geometry in
        geometry.size.height
      } action: { height in
        tallest = max(tallest, min(height, ThemeSizes.requestContentLimit))
      }
    }
    .scrollPosition(id: $topRow, anchor: .top)
    .scrollBounceBehavior(.basedOnSize)
    .frame(minHeight: min(tallest, ThemeSizes.requestBlockLeast), maxHeight: tallest)
    .modifier(CodeBlock())
    .accessibilityElement(children: .contain)
    .accessibilityLabel(label)
    .background {
      keys
    }
  }

  private var keys: some View {
    Group {
      Button("Scroll down") {
        scroll(by: ThemeSizes.scrolledRows)
      }
      .keyboardShortcut(scrollsWithKeys ? KeyboardShortcut(.downArrow, modifiers: []) : nil)
      Button("Scroll up") {
        scroll(by: -ThemeSizes.scrolledRows)
      }
      .keyboardShortcut(scrollsWithKeys ? KeyboardShortcut(.upArrow, modifiers: []) : nil)
    }
    .buttonStyle(.plain)
    .opacity(ThemeOpacity.hidden)
    .accessibilityHidden(true)
  }

  private func scroll(by rows: Int) {
    topRow = min(max((topRow ?? 0) + rows, 0), max(rowCount - 1, 0))
  }
}
