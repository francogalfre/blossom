import Bridge
import SwiftUI

struct IntroductionKeyboardView: View {
  let shortcut: Shortcut
  let accent: Accent
  let useAnotherShortcut: () -> Void
  let skip: (_ isChosenWithVoiceOver: Bool) -> Void

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      VStack(alignment: .leading, spacing: ThemeSpacing.introductionBlock) {
        HStack(spacing: ThemeSpacing.pressItem) {
          Text("Press")
            .font(ThemeTypography.welcomeTitle)
            .foregroundStyle(ThemeColors.text)
          ForEach(shortcut.modifierSymbols + [shortcut.key], id: \.self) { key in
            keycap(key)
          }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text("Press \(shortcut.spokenKeys)"))
        .accessibilityAddTraits(.isHeader)
        Text(
          "Blossom never takes your keyboard by itself. This shortcut is how you hand it over, from any app."
        )
        .font(ThemeTypography.body)
        .lineSpacing(ThemeSpacing.introductionLeading)
        .foregroundStyle(ThemeColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
        waiting
      }
      .padding(.top, ThemeSpacing.introductionTop)
      .padding(.horizontal, ThemeSpacing.introductionEdge)
      .padding(.bottom, ThemeSpacing.introductionEdge)
      IntroductionFooterView {
        IntroductionLinkView(title: "Use another shortcut") { _ in
          useAnotherShortcut()
        }
      } trailing: {
        IntroductionLinkView(title: "Skip", action: skip)
      }
    }
  }

  private var waiting: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    return HStack(spacing: ThemeSpacing.waitingFieldItem) {
      SpinnerView()
      Text("Waiting for you to press it")
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.text)
        .lineLimit(1)
      Spacer(minLength: 0)
    }
    .padding(.horizontal, ThemeSpacing.waitingFieldEdge)
    .frame(height: ThemeSizes.requestControl)
    .background(ThemeColors.raised, in: shape)
    .overlay(shape.strokeBorder(ThemeAccents.color(of: accent), lineWidth: ThemeSizes.focusRing))
    .accessibilityElement(children: .combine)
  }

  private func keycap(_ key: String) -> some View {
    Text(verbatim: key)
      .font(ThemeTypography.largeKeycap)
      .foregroundStyle(ThemeColors.text)
      .padding(.horizontal, ThemeSpacing.largeKeycapHorizontal)
      .frame(height: ThemeSizes.largeKeycap)
      .overlay(
        RoundedRectangle(cornerRadius: ThemeRadii.largeKeycap, style: .continuous)
          .strokeBorder(ThemeColors.largeKeycapBorder, lineWidth: ThemeSizes.hairline)
      )
      .fixedSize()
  }
}
