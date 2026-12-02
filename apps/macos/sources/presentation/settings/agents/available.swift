import Bridge
import SwiftUI

struct OfferedAdapterView: View {
  let model: SettingsModel
  let adapter: OfferedAdapter
  let isInstalling: Bool
  let isBusy: Bool

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack(spacing: ThemeSpacing.adapterRowItem) {
        VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            Text(verbatim: adapter.displayName)
              .font(ThemeTypography.rowTitle)
              .foregroundStyle(ThemeWindowColors.text)
            Text(verbatim: adapter.version)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeWindowColors.textTertiary)
              .monospacedDigit()
          }
          Text(verbatim: adapter.description)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textSecondary)
        }
        .lineLimit(1)
        .accessibilityElement(children: .combine)
        Spacer(minLength: 0)
        action
      }
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .frame(height: ThemeSizes.pluginRow)
      AdapterFactsView(adapter: adapter)
        .padding(.horizontal, ThemeSpacing.rowEdge)
        .padding(.bottom, ThemeSpacing.rowEdge)
    }
  }

  @ViewBuilder private var action: some View {
    if isInstalling {
      Text("Installing…")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize()
    } else {
      WindowButtonView(title: "Install", isPrimary: false) {
        model.install(adapter)
      }
      .disabled(isBusy || !adapter.canBeInstalled)
      .accessibilityLabel("Install \(adapter.displayName), which runs as you, outside the sandbox")
    }
  }
}
