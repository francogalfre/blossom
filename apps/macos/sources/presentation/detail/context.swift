import SwiftUI

struct ContextView: View {
  let labels: [String]

  var body: some View {
    HStack(spacing: ThemeSpacing.contextItem) {
      ForEach(Array(labels.enumerated()), id: \.offset) { _, label in
        Text(verbatim: label)
          .font(ThemeTypography.code)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .truncationMode(.middle)
          .modifier(ChipOutline(border: ThemeColors.hairline))
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .clipped()
    .accessibilityElement(children: .combine)
    .accessibilityLabel(Text("Context"))
    .accessibilityValue(Text(verbatim: labels.joined(separator: ", ")))
  }
}
