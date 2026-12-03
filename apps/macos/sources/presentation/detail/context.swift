import Bridge
import SwiftUI

struct ContextView: View {
  let application: AgentApplication?
  let labels: [String]

  var body: some View {
    HStack(spacing: ThemeSpacing.contextItem) {
      if let application {
        Text(Self.name(of: application))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .modifier(ChipBorder(border: ThemeColors.hairline))
      }
      ForEach(Array(labels.enumerated()), id: \.offset) { _, label in
        Text(verbatim: label)
          .font(ThemeTypography.code)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .truncationMode(.middle)
          .modifier(ChipBorder(border: ThemeColors.hairline))
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .clipped()
    .accessibilityElement(children: .combine)
    .accessibilityLabel(Text("Context"))
    .accessibilityValue(Text(verbatim: spokenValue))
  }

  private var spokenValue: String {
    let spokenApplication = application.map { String(localized: Self.name(of: $0)) }
    return ([spokenApplication].compactMap { $0 } + labels).joined(separator: ", ")
  }

  private static func name(of application: AgentApplication) -> LocalizedStringResource {
    switch application {
    case .t3Code: "In T3 Code"
    case .orca: "In Orca"
    }
  }
}
