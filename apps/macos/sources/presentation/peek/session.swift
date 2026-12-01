import Bridge
import SwiftUI

struct SessionRowView: View {
  let row: SessionRow
  let accent: Accent
  let open: () -> Void
  @State private var isUnderThePointer = false

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.row, style: .continuous)

    Button(action: open) {
      HStack(spacing: ThemeSpacing.rowItem) {
        StatusIconView(badge: row.badge)
          .accessibilityHidden(row.badge != nil)
        VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
          title
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeColors.text)
          if let reason = row.reason {
            Text(verbatim: reason)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.textSecondary)
          }
        }
        .lineLimit(1)
        Spacer(minLength: ThemeSpacing.rowItem)
        trailing
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .frame(height: row.reason == nil ? ThemeSizes.row : ThemeSizes.tallRow)
      .background(isRaised ? ThemeColors.raised : ThemeColors.notch, in: shape)
      .overlay {
        if row.isSelected {
          shape.strokeBorder(ThemeAccents.color(of: accent), lineWidth: ThemeSizes.focusRing)
        }
      }
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .onHover { isUnderThePointer = $0 }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(row.isSelected ? .isSelected : [])
  }

  private var isRaised: Bool {
    isUnderThePointer || row.isSelected || row.badge == .needsYou
  }

  private var title: Text {
    row.title.map { Text(verbatim: $0) } ?? Text("Untitled session")
  }

  @ViewBuilder private var trailing: some View {
    switch row.badge {
    case nil:
      Text(startedWorking, style: .timer)
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
    case .needsYou:
      ChipView(
        label: "Needs you",
        color: ThemeColors.needsYou,
        border: ThemeColors.needsYouChipBorder
      )
    case .failed:
      ChipView(label: "Failed", color: ThemeColors.failed, border: ThemeColors.failedChipBorder)
    case .done:
      ChipView(label: "Done", color: ThemeColors.done, border: ThemeColors.doneChipBorder)
    }
  }

  private var startedWorking: Date {
    Date(
      timeIntervalSince1970: TimeInterval(row.sinceEpochMilliseconds) / Self.millisecondsInASecond)
  }

  private static let millisecondsInASecond: TimeInterval = 1000
}
