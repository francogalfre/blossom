import Bridge
import SwiftUI

struct AboutPaneView: View {
  let model: SettingsModel
  let preferences: Preferences

  var body: some View {
    SettingsPaneView(title: "About") {
      HStack(spacing: ThemeSpacing.aboutIdentityItem) {
        MarkShape()
          .fill(.tint)
          .frame(width: ThemeSizes.aboutMark, height: ThemeSizes.aboutMark)
          .accessibilityHidden(true)
        VStack(alignment: .leading, spacing: ThemeSpacing.aboutLine) {
          Text("Blossom")
            .font(ThemeTypography.title)
            .foregroundStyle(ThemeWindowColors.text)
          Text("Version \(model.version)")
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeWindowColors.textSecondary)
          Text("Open source, MIT")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textTertiary)
        }
        Spacer(minLength: ThemeSpacing.rowEdge)
        checkForUpdates
      }
      SettingsGroupView(caption: "Updates") {
        SettingsRowView(label: "Check for updates automatically") {
          SwitchView(
            label: "Check for updates automatically",
            isOn: Binding(
              get: { preferences.checksForUpdates },
              set: { model.change(.checksForUpdates(checksForUpdates: $0)) }
            )
          )
        }
      }
      HStack(spacing: ThemeSpacing.aboutLink) {
        link("GitHub", to: SettingsLinks.repository)
        link("Licenses", to: SettingsLinks.licenses)
        link("Adapter protocol", to: SettingsLinks.adapterProtocol)
      }
    }
  }

  private var checkForUpdates: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    return Button(action: {}) {
      Text("Check for Updates…")
        .font(ThemeTypography.button)
        .foregroundStyle(ThemeWindowColors.text)
        .padding(.horizontal, ThemeSpacing.controlEdge)
        .frame(height: ThemeSizes.control)
        .background(ThemeWindowColors.controlFill, in: shape)
        .overlay(shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline))
    }
    .buttonStyle(.plain)
    .disabled(true)
    .opacity(ThemeOpacity.disabled)
  }

  private func link(_ title: LocalizedStringKey, to destination: URL) -> some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)

    return Link(destination: destination) {
      Text(title)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .underline()
        .contentShape(shape)
        .modifier(FocusRing(outline: shape))
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
  }
}
