import Bridge
import SwiftUI

struct PlanBlockView: View {
  let block: PlanBlock

  var body: some View {
    content
      .foregroundStyle(block.isQuoted ? ThemeColors.textSecondary : ThemeColors.text)
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.leading, block.isQuoted ? ThemeSpacing.planIndent : 0)
      .overlay(alignment: .leading) {
        if block.isQuoted {
          Rectangle()
            .fill(ThemeColors.textTertiary)
            .frame(width: ThemeSizes.quoteBar)
        }
      }
  }

  @ViewBuilder private var content: some View {
    switch block.kind {
    case .heading(let level, let spans):
      Text(
        PlanText.attributed(
          spans,
          font: level <= 2 ? ThemeTypography.planHeading : ThemeTypography.planSubheading,
          isHeading: true
        )
      )
      .fixedSize(horizontal: false, vertical: true)
      .accessibilityAddTraits(.isHeader)
    case .paragraph(let spans):
      text(spans)
    case .item(let depth, let marker, let spans):
      HStack(alignment: .firstTextBaseline, spacing: ThemeSpacing.planMarker) {
        Self.marker(marker)
          .foregroundStyle(ThemeColors.textSecondary)
        text(spans)
      }
      .padding(.leading, ThemeSpacing.planIndent * CGFloat(depth))
      .accessibilityElement(children: .ignore)
      .accessibilityLabel(
        SpokenAnnouncement.sentence(Self.spoken(marker), PlanText.plain(spans))
      )
    case .code(let code):
      Text(verbatim: code)
        .font(ThemeTypography.code)
        .fixedSize(horizontal: false, vertical: true)
        .padding(.vertical, ThemeSpacing.listVertical)
        .padding(.horizontal, ThemeSpacing.listHorizontal)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
          ThemeColors.raised,
          in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
        )
    case .rule:
      HairlineView()
        .padding(.vertical, ThemeSpacing.planBlock)
        .accessibilityHidden(true)
    case .table(let rows):
      PlanTableView(rows: rows)
    }
  }

  private func text(_ spans: [PlanSpan]) -> some View {
    Text(PlanText.attributed(spans, font: ThemeTypography.body, isHeading: false))
      .fixedSize(horizontal: false, vertical: true)
  }

  @ViewBuilder private static func marker(_ marker: PlanItemMarker) -> some View {
    switch marker {
    case .bullet:
      Text(verbatim: "•")
        .font(ThemeTypography.body)
    case .ordered(let number):
      Text(verbatim: "\(number).")
        .font(ThemeTypography.caption)
    case .task(let isDone):
      Image(systemName: isDone ? ThemeSymbols.doneTask : ThemeSymbols.openTask)
        .font(ThemeTypography.caption)
    }
  }

  private static func spoken(_ marker: PlanItemMarker) -> String {
    switch marker {
    case .bullet: String(localized: "Item")
    case .ordered(let number): String(localized: "Step \(Int(number))")
    case .task(let isDone): isDone ? String(localized: "Done") : String(localized: "To do")
    }
  }
}
