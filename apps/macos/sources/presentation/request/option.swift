import Bridge
import SwiftUI

struct QuestionOptionButton: View {
  let option: QuestionOption
  let position: Int
  let answer: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: answer) {
      HStack(spacing: ThemeSpacing.controlItem) {
        Text(verbatim: option.name)
          .font(ThemeTypography.button)
          .lineLimit(ThemeSizes.questionOptionLineLimit)
          .multilineTextAlignment(.leading)
        Spacer(minLength: 0)
        if let keycap {
          KeycapView(key: keycap, isOnPrimary: false)
        }
      }
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .padding(.vertical, ThemeSpacing.optionVertical)
      .frame(minHeight: ThemeSizes.requestControl)
      .foregroundStyle(ThemeColors.text)
      .background(ThemeColors.raised, in: shape)
      .overlay(shape.strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline))
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .keyboardShortcut(shortcut)
  }

  private var keycap: LocalizedStringKey? {
    switch position {
    case 1: "1"
    case 2: "2"
    case 3: "3"
    case 4: "4"
    default: nil
    }
  }

  private var shortcut: KeyboardShortcut? {
    guard keycap != nil else { return nil }
    return KeyboardShortcut(KeyEquivalent(Character(String(position))), modifiers: [])
  }
}
