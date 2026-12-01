import Bridge
import SwiftUI

struct RequestSourceView: View {
  let source: RequestSource

  var body: some View {
    HStack(alignment: .firstTextBaseline, spacing: ThemeSpacing.chipItem) {
      if source.isLookalike {
        ChipView(
          label: "Look-alike",
          color: ThemeColors.failed,
          border: ThemeColors.failedChipBorder
        )
      }
      Text(verbatim: Self.sentence(of: source))
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      Spacer(minLength: 0)
    }
    .padding(.leading, ThemeSizes.headerTile + ThemeSpacing.headerItem)
    .accessibilityElement(children: .combine)
  }

  static func sentence(of source: RequestSource) -> String {
    guard let name = source.adapterName, let position = source.position else {
      return String(localized: "From an adapter Blossom cannot name")
    }
    let from = String(localized: "From adapter \(Int(position)) in Agents settings, “\(name)”")
    guard source.isLookalike else { return from }
    return SpokenAnnouncement.sentence(
      String(localized: "An agent of another adapter looks the same"),
      from
    )
  }
}
