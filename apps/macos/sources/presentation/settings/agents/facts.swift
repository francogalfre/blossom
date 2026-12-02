import Bridge
import SwiftUI

struct AdapterFactsView: View {
  let adapter: OfferedAdapter

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.pluginPermission) {
      Text(
        "It runs as you, outside the sandbox: it can read your files and reach the network like any program you start."
      )
      .font(ThemeTypography.body)
      .foregroundStyle(ThemeWindowColors.text)
      .fixedSize(horizontal: false, vertical: true)
      if adapter.hooks.isEmpty {
        Text("It installs no hooks.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
      } else {
        VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
          Text("Its hooks go into these files of \(adapter.tool)")
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeWindowColors.text)
          ForEach(adapter.hooks, id: \.self) { file in
            Text(verbatim: file)
              .font(ThemeTypography.code)
              .foregroundStyle(ThemeWindowColors.textSecondary)
          }
        }
        .accessibilityElement(children: .combine)
      }
      HStack(spacing: ThemeSpacing.link) {
        battery
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
        Text(verbatim: Int64(clamping: adapter.size).formatted(.byteCount(style: .file)))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .monospacedDigit()
        if let readme = URL(string: adapter.readme) {
          Link(destination: readme) {
            SettingsLinkView(title: "README")
          }
          .buttonStyle(.plain)
          .focusEffectDisabled()
          .accessibilityLabel("Read the README of \(adapter.displayName)")
        }
      }
    }
  }

  private var battery: Text {
    adapter.hasPassed
      ? Text("Passed its tests in the build that published it")
      : Text("Did not pass its tests")
  }
}
