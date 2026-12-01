import SwiftUI

struct OutputView: View {
  let lines: [String]
  @State private var linesHeight: CGFloat = 0

  var body: some View {
    ScrollViewReader { list in
      ScrollView {
        VStack(alignment: .leading, spacing: 0) {
          ForEach(Array(lines.enumerated()), id: \.offset) { index, line in
            Text(verbatim: line)
              .font(ThemeTypography.requestCode)
              .foregroundStyle(
                index == lines.count - 1 ? ThemeColors.text : ThemeColors.textSecondary
              )
              .lineLimit(1)
              .truncationMode(.tail)
              .frame(maxWidth: .infinity, alignment: .leading)
              .clipped()
              .id(index)
          }
        }
        .padding(.vertical, ThemeSpacing.codeVertical)
        .padding(.horizontal, ThemeSpacing.codeHorizontal)
        .onGeometryChange(for: CGFloat.self) { geometry in
          geometry.size.height
        } action: { height in
          linesHeight = height
        }
      }
      .scrollBounceBehavior(.basedOnSize)
      .frame(height: min(linesHeight, ThemeSizes.detailOutputLimit))
      .modifier(CodeBlock())
      .onChange(of: lines, initial: true) { _, lines in
        list.scrollTo(lines.count - 1, anchor: .bottom)
      }
      .onChange(of: linesHeight) {
        list.scrollTo(lines.count - 1, anchor: .bottom)
      }
    }
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text("Output"))
    .accessibilityValue(Text(verbatim: lines.joined(separator: "\n")))
  }
}
