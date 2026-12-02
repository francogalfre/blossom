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
        StatusIconView(badge: row.badge, fraction: row.progress?.fraction)
          .accessibilityHidden(row.badge != nil)
        VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
          heading
          secondLine
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
        }
        .lineLimit(1)
        Spacer(minLength: ThemeSpacing.rowItem)
        trailing
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .frame(height: isTall ? ThemeSizes.tallRow : ThemeSizes.row)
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

  private var isRun: Bool {
    !row.stages.isEmpty
  }

  private var isTall: Bool {
    isRun || row.reason != nil
  }

  private var isRaised: Bool {
    isUnderThePointer || row.isSelected || row.badge == .needsYou
  }

  private var heading: some View {
    HStack(spacing: ThemeSpacing.rowBranch) {
      row.displayTitle
        .foregroundStyle(ThemeColors.text)
        .layoutPriority(1)
      if let branch = row.branch {
        Text(verbatim: branch)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
    .font(ThemeTypography.body)
  }

  @ViewBuilder private var secondLine: some View {
    if isRun {
      HStack(spacing: ThemeSpacing.rowItem) {
        StageBarView(stages: row.stages, stage: row.stage)
          .layoutPriority(1)
        Text(verbatim: Self.secondLine(of: row) ?? "")
          .accessibilityHidden(Self.secondLine(of: row) == nil)
      }
    } else if let reason = Self.secondLine(of: row) {
      Text(verbatim: reason)
    }
  }

  static func secondLine(of row: SessionRow) -> String? {
    if !row.stages.isEmpty, row.badge == .failed, let stage = row.stage {
      return String(localized: "Stopped at \(stage.name)")
    }
    return row.reason
  }

  @ViewBuilder private var trailing: some View {
    switch row.badge {
    case nil:
      if let subagents = row.subagents {
        ChipView(
          label: "\(Int(subagents)) subagents",
          color: ThemeColors.textSecondary,
          border: ThemeColors.hairline
        )
        .rollingDigits(Double(subagents))
      }
      Group {
        if let stage = row.stage {
          Text("\(stage.name) · \(Int(stage.position)) of \(Int(stage.count))")
            .rollingDigits(Double(stage.position))
            .accessibilityLabel(Text(verbatim: stage.name))
        } else if let progress = row.progress {
          ProgressCountView(progress: progress)
        } else {
          ElapsedView(beginning: row.statusBeginning, rollsOnlyMinutes: false)
        }
      }
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeColors.textSecondary)
      .lineLimit(1)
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
}
