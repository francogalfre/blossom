import Bridge
import SwiftUI

struct ReplyHeadlineView: View {
  let reply: ShownReply

  var body: some View {
    HStack(alignment: .top, spacing: ThemeSpacing.headerItem) {
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        reply.detail.row.displayTitle
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.text)
        Text(verbatim: line)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
      .lineLimit(1)
      Spacer(minLength: ThemeSpacing.headerItem)
      if reply.isWorking {
        ElapsedView(beginning: reply.detail.row.statusBeginning, rollsOnlyMinutes: false)
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.textSecondary)
      } else if reply.detail.row.badge == .failed {
        ChipView(label: "Failed", color: ThemeColors.failed, border: ThemeColors.failedChipBorder)
      } else {
        ChipView(label: "Done", color: ThemeColors.done, border: ThemeColors.doneChipBorder)
      }
    }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isHeader)
  }

  private var line: String {
    let status = status
    guard let branch = reply.detail.row.branch else { return status }
    return String(localized: "\(status) · \(branch)")
  }

  private var status: String {
    if reply.isWorking {
      return reply.detail.row.badge == .needsYou
        ? String(localized: "Needs you") : String(localized: "Working")
    }
    let isFailed = reply.detail.row.badge == .failed
    guard let seconds = reply.workedSeconds else {
      return isFailed ? String(localized: "Failed") : String(localized: "Done")
    }
    let worked = ToastMessageView.worked(seconds)
    return isFailed
      ? String(localized: "Failed after \(worked)") : String(localized: "Done in \(worked)")
  }
}
