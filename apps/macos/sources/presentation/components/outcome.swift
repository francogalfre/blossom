import Bridge
import SwiftUI

struct OutcomeChipView: View {
  let badge: Badge

  var body: some View {
    switch badge {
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
