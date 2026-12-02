import Bridge
import SwiftUI

struct PeekIndicatorView: View {
  let indicator: PluginIndicator
  let opens: (() -> Void)?

  var body: some View {
    if let opens {
      Button(action: opens) {
        chip
          .contentShape(RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous))
      }
      .buttonStyle(.pressing)
      .accessibilityHint(Text("Opens the panel of its plugin"))
    } else {
      chip
    }
  }

  private var chip: some View {
    ChipView(
      clipped: Text(verbatim: indicator.label).foregroundStyle(ThemeColors.textSecondary)
        + Text(verbatim: " ")
        + Text(verbatim: indicator.value).foregroundStyle(ThemeColors.text),
      color: ThemeColors.textSecondary,
      border: ThemeColors.hairline
    )
    .rollingDigits(indicator.value)
  }
}
