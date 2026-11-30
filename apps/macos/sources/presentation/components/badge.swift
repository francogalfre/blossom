import Bridge
import SwiftUI

struct BadgeView: View {
  let badge: Badge

  var body: some View {
    Circle()
      .fill(color)
      .frame(width: ThemeSizes.badge, height: ThemeSizes.badge)
      .accessibilityElement()
      .accessibilityLabel(label)
  }

  private var color: Color {
    switch badge {
    case .needsYou: ThemeColors.needsYou
    case .failed: ThemeColors.failed
    case .done: ThemeColors.done
    }
  }

  private var label: Text {
    switch badge {
    case .needsYou: Text("An agent needs you")
    case .failed: Text("An agent failed")
    case .done: Text("An agent is done")
    }
  }
}
