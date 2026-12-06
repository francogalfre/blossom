import Bridge
import SwiftUI

struct AboutPaneView: View {
  private static let diagnosticNote: LocalizedStringResource =
    "Copy puts exactly the text above on the clipboard. Blossom sends it nowhere: paste it where you choose, such as an issue."
  private static let copied: LocalizedStringResource = "Copied"

  let model: SettingsModel
  let preferences: Preferences

  var body: some View {
    SettingsPaneView(title: "About") {
      HStack(spacing: ThemeSpacing.aboutIdentityItem) {
        Image(nsImage: NSApp.applicationIconImage)
          .resizable()
          .frame(width: ThemeSizes.aboutIcon, height: ThemeSizes.aboutIcon)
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
      SettingsGroupView(caption: "Diagnostics", note: Self.diagnosticNote) {
        diagnostic
      }
      HStack(spacing: ThemeSpacing.link) {
        link("GitHub", to: SettingsLinks.repository)
        link("Licenses", to: SettingsLinks.licenses)
        link("Adapter protocol", to: SettingsLinks.adapterProtocol)
      }
    }
  }

  private var diagnostic: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.rowEdge) {
      Text(verbatim: model.diagnostic)
        .font(ThemeTypography.code)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .textSelection(.enabled)
        .frame(maxWidth: .infinity, alignment: .leading)
        .fixedSize(horizontal: false, vertical: true)
        .accessibilityLabel(Text("Diagnostics to copy"))
        .accessibilityValue(Text(verbatim: model.diagnostic))
      HStack(spacing: ThemeSpacing.rowControlItem) {
        Spacer(minLength: 0)
        if model.hasCopiedDiagnostic {
          Text(Self.copied)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textTertiary)
        }
        WindowButtonView(title: "Copy Diagnostics", isPrimary: false) {
          model.copyDiagnostic()
        }
      }
    }
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .padding(.vertical, ThemeSpacing.rowEdge)
    .onChange(of: model.hasCopiedDiagnostic) { _, hasCopied in
      if hasCopied {
        AccessibilityNotification.Announcement(String(localized: Self.copied)).post()
      }
    }
  }

  @ViewBuilder private var checkForUpdates: some View {
    switch model.updates {
    case .allowed:
      WindowButtonView(title: "Check for Updates…", isPrimary: false) {
        model.checkForUpdates()
      }
    case .refused(let refusal):
      Text(Self.reason(of: refusal))
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .multilineTextAlignment(.trailing)
        .fixedSize(horizontal: false, vertical: true)
    case nil:
      WindowButtonView(title: "Check for Updates…", isPrimary: false) {}
        .disabled(true)
        .opacity(ThemeOpacity.disabled)
    }
  }

  private static func reason(of refusal: UpdateRefusal) -> LocalizedStringResource {
    switch refusal {
    case .developmentBuild:
      "A development build does not update itself. Build it again from the source instead."
    case .noKey:
      "This build has no key to check updates with, so it never looks for them."
    case .translocated, .readOnlyVolume:
      "Blossom cannot update itself from where it is. Move it to the Applications folder, open it from there, and check again."
    case .unwritableFolder:
      "Blossom cannot update itself in this folder. Move it to a folder you can change, such as Applications."
    }
  }

  private func link(_ title: LocalizedStringKey, to destination: URL) -> some View {
    Link(destination: destination) {
      SettingsLinkView(title: title)
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
  }
}
