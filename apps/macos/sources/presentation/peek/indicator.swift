import Bridge
import SwiftUI

struct PeekIndicatorView: View {
  let indicator: PluginIndicator
  let opens: (() -> Void)?

  var body: some View {
    if let opens {
      Button(action: opens) {
        chip
      }
      .buttonStyle(.plain)
    } else {
      chip
    }
  }

  private var chip: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)

    return HStack(spacing: ThemeSpacing.indicatorItem) {
      Text(verbatim: indicator.label)
        .foregroundStyle(ThemeColors.textSecondary)
      Text(verbatim: indicator.value)
        .foregroundStyle(ThemeColors.text)
    }
    .font(ThemeTypography.label)
    .lineLimit(1)
    .padding(.vertical, ThemeSpacing.chipVertical)
    .padding(.horizontal, ThemeSpacing.chipHorizontal)
    .overlay(shape.strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline))
    .contentShape(shape)
    .fixedSize(horizontal: false, vertical: true)
    .accessibilityElement(children: .combine)
  }
}
