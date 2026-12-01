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
            label: Text("Check for updates automatically"),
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
    WindowButtonView(title: "Check for Updates…", isPrimary: false) {}
      .disabled(true)
      .opacity(ThemeOpacity.disabled)
  }

  private func link(_ title: LocalizedStringKey, to destination: URL) -> some View {
    Link(destination: destination) {
      SettingsLinkLabel(title: title)
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
  }
}
