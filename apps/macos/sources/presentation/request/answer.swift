import Bridge
import SwiftUI

struct RequestAnswerButton: View {
  let option: PermissionOption
  let hasKey: Bool
  let canBeClicked: Bool
  let answer: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: answer) {
      HStack(spacing: ThemeSpacing.controlItem) {
        Text(verbatim: option.name)
          .font(ThemeTypography.button)
          .lineLimit(1)
        if hasKey {
          KeycapView(key: keycap, isOnPrimary: isPrimary)
        }
      }
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(maxWidth: .infinity)
      .frame(height: ThemeSizes.requestControl)
      .foregroundStyle(isPrimary ? ThemeColors.onPrimary : ThemeColors.text)
      .background(isPrimary ? ThemeColors.primaryFill : ThemeColors.raised, in: shape)
      .overlay(
        shape.strokeBorder(
          isPrimary ? ThemeColors.primaryFill : ThemeColors.hairline,
          lineWidth: ThemeSizes.hairline
        )
      )
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .keyboardShortcut(hasKey ? shortcut : nil)
    .disabled(!canBeClicked)
    .opacity(canBeClicked ? ThemeOpacity.shown : ThemeOpacity.disabled)
  }

  private var isPrimary: Bool {
    option.kind == .allowOnce && hasKey
  }

  private var keycap: LocalizedStringKey {
    switch option.kind {
    case .allowOnce: "A"
    case .allowAlways: "⇧A"
    case .rejectOnce: "D"
    case .rejectAlways: "⇧D"
    }
  }

  private var shortcut: KeyboardShortcut {
    switch option.kind {
    case .allowOnce: KeyboardShortcut("a", modifiers: [])
    case .allowAlways: KeyboardShortcut("a", modifiers: .shift)
    case .rejectOnce: KeyboardShortcut("d", modifiers: [])
    case .rejectAlways: KeyboardShortcut("d", modifiers: .shift)
    }
  }
}
