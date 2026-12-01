import Bridge
import SwiftUI

struct RequestHeaderView: View {
  let agent: Tile

  var body: some View {
    HStack(spacing: ThemeSpacing.headerItem) {
      TileView(tile: agent, size: .header)
        .accessibilityHidden(true)
      Text(verbatim: Self.title(of: agent))
        .font(ThemeTypography.title)
        .foregroundStyle(ThemeColors.text)
        .lineLimit(1)
      Spacer(minLength: 0)
      ChipView(
        label: "Needs you",
        color: ThemeColors.needsYou,
        border: ThemeColors.needsYouChipBorder
      )
    }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isHeader)
  }

  static func title(of agent: Tile) -> String {
    String(localized: "\(agent.displayName) needs permission")
  }
}
