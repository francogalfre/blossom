import Bridge
import SwiftUI

struct IntroductionRosterView: View {
  let adapters: [Adapter]
  let openSettings: () -> Void
  @State private var listHeight: CGFloat = 0

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        Text(verbatim: IntroductionView.heading(of: .agents))
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.text)
          .accessibilityAddTraits(.isHeader)
        Text(
          adapters.isEmpty
            ? "Blossom is not watching any agent yet. Add one in Settings, under Agents."
            : "These are the agents Blossom watches. Add or remove one in Settings, under Agents."
        )
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      }
      if !adapters.isEmpty {
        ScrollView {
          VStack(spacing: ThemeSpacing.listRow) {
            ForEach(adapters, id: \.identifier) { adapter in
              row(of: adapter)
            }
          }
          .onGeometryChange(for: CGFloat.self) { geometry in
            geometry.size.height
          } action: { height in
            listHeight = height
          }
        }
        .scrollBounceBehavior(.basedOnSize)
        .frame(height: min(listHeight, ThemeSizes.introductionListLimit))
      }
      MenuEntryView(label: "Open Settings", accent: nil, choose: openSettings) {
        KeycapView(key: "⌘,", isOnPrimary: false)
      }
    }
  }

  private func row(of adapter: Adapter) -> some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      tile(of: adapter)
        .accessibilityHidden(true)
      Text(verbatim: adapter.name)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.text)
        .lineLimit(1)
      Spacer(minLength: ThemeSpacing.rowItem)
      activity(of: adapter)
    }
    .padding(.horizontal, ThemeSpacing.listRowEdge)
    .frame(height: ThemeSizes.row)
    .accessibilityElement(children: .combine)
  }

  @ViewBuilder
  private func tile(of adapter: Adapter) -> some View {
    if let tile = adapter.tile {
      TileView(tile: tile, size: .regular)
    } else {
      RoundedRectangle(cornerRadius: TileSize.regular.radius, style: .continuous)
        .strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline)
        .frame(width: TileSize.regular.side, height: TileSize.regular.side)
    }
  }

  @ViewBuilder
  private func activity(of adapter: Adapter) -> some View {
    switch adapter.activity {
    case .off: state("Off")
    case .starting: state("Starting")
    case .idle: state("Idle")
    case .active(let sessionCount): state("\(Int(sessionCount)) sessions")
    case .stopped:
      ChipView(label: "Stopped", color: ThemeColors.failed, border: ThemeColors.failedChipBorder)
    }
  }

  private func state(_ label: LocalizedStringKey) -> some View {
    Text(label)
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeColors.textSecondary)
      .fixedSize()
  }
}
