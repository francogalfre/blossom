import SwiftUI

struct FocusRing<Outline: InsettableShape>: ViewModifier {
  let outline: Outline
  @Environment(\.isFocused) private var isFocused

  func body(content: Content) -> some View {
    content.overlay {
      if isFocused {
        outline
          .inset(by: -(ThemeSpacing.focusRingGap + ThemeSizes.focusRing))
          .strokeBorder(.tint, lineWidth: ThemeSizes.focusRing)
      }
    }
  }
}
