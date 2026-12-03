import SwiftUI

struct ReplySuggestionsView: View {
  static let suggestions: [LocalizedStringResource] = [
    "Run the tests",
    "Commit this",
    "Undo it",
  ]

  let choose: (String) -> Void

  var body: some View {
    HStack(spacing: ThemeSpacing.chipItem) {
      ForEach(Self.suggestions.indices, id: \.self) { index in
        let suggestion = String(localized: Self.suggestions[index])
        Button {
          choose(suggestion)
        } label: {
          Text(verbatim: suggestion)
            .font(ThemeTypography.label)
            .foregroundStyle(ThemeColors.text)
            .lineLimit(1)
            .fixedSize()
            .padding(.vertical, ThemeSpacing.suggestionVertical)
            .padding(.horizontal, ThemeSpacing.suggestionHorizontal)
            .background(
              ThemeColors.raised,
              in: RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.pressing)
        .accessibilityHint(Text("Puts it in the field. Return sends it."))
      }
    }
  }
}
