import Bridge
import SwiftUI

struct InboxRowView: View {
  private static let refresh: TimeInterval = 30

  let model: NotchModel
  let row: InboxRow
  @State private var isUnderThePointer = false
  @Environment(\.isInSight) private var isInSight

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.inboxRow, style: .continuous)

    VStack(alignment: .leading, spacing: ThemeSpacing.inboxRowBlock) {
      Button {
        model.choose(row)
      } label: {
        summary
          .contentShape(Rectangle())
      }
      .buttonStyle(.plain)
      .accessibilityElement(children: .combine)
      .accessibilityAddTraits(row.isSelected ? .isSelected : [])
      if row.isSelected {
        InboxOpenedView(model: model, row: row)
      }
    }
    .padding(ThemeSpacing.inboxRowEdge)
    .background(
      isUnderThePointer || row.isSelected ? ThemeColors.raised : ThemeColors.notch, in: shape
    )
    .overlay {
      if row.isSelected {
        shape.strokeBorder(ThemeAccents.color(of: model.accent), lineWidth: ThemeSizes.inboxRing)
      }
    }
    .onHover { isUnderThePointer = $0 }
  }

  private var summary: some View {
    HStack(alignment: .top, spacing: ThemeSpacing.rowItem) {
      TileView(tile: row.agent, size: .regular)
        .accessibilityHidden(true)
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        Text(verbatim: InboxWords.heading(of: row))
          .font(ThemeTypography.rowTitle)
          .foregroundStyle(ThemeColors.text)
        Text(verbatim: InboxWords.detail(of: row))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
      .lineLimit(1)
      Spacer(minLength: ThemeSpacing.rowItem)
      TimelineView(
        ClockSchedule(beginning: arrival, interval: Self.refresh, isPaused: !isInSight)
      ) { context in
        Text(verbatim: InboxWords.age(since: row.atEpochMilliseconds, at: context.date))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
      }
    }
  }

  private var arrival: Date {
    Date(epochMilliseconds: row.atEpochMilliseconds)
  }
}
