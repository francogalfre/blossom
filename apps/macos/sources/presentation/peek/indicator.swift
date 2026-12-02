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

  @ViewBuilder private var chip: some View {
    if let timer = indicator.timer {
      TimerView(timer: timer) { reading in
        if reading.hasEnded {
          chip(saying: indicator.value)
            .rollingDigits(indicator.value)
        } else {
          chip(saying: reading.clock)
            .rollingDigits(reading.count)
            .accessibilityLabel(
              Text(verbatim: indicator.label) + Text(verbatim: ", ")
                + Text(verbatim: reading.spoken)
            )
        }
      }
    } else {
      chip(saying: indicator.value)
        .rollingDigits(indicator.value)
    }
  }

  private func chip(saying value: String) -> some View {
    ChipView(
      clipped: Text(verbatim: indicator.label).foregroundStyle(ThemeColors.textSecondary)
        + Text(verbatim: " ")
        + Text(verbatim: value).foregroundStyle(ThemeColors.text),
      color: ThemeColors.textSecondary,
      border: ThemeColors.hairline
    )
  }
}
