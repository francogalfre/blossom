import Bridge
import SwiftUI

struct PluginGrantsView: View {
  let grants: [PluginGrant]

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.groupCaption) {
      VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
        Text("By permission")
          .font(ThemeTypography.rowTitle)
          .foregroundStyle(ThemeWindowColors.text)
          .accessibilityAddTraits(.isHeader)
        Text("What you granted, and the plugins that hold it.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
      }
      VStack(spacing: 0) {
        ForEach(Array(grants.enumerated()), id: \.offset) { position, grant in
          if position > 0 {
            RowSeparatorView()
          }
          row(of: grant)
        }
      }
      .modifier(SettingsContainer())
    }
  }

  private func row(of grant: PluginGrant) -> some View {
    HStack(alignment: .firstTextBaseline, spacing: ThemeSpacing.adapterRowItem) {
      VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
        title(of: grant.kind)
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.text)
        target(of: grant)
          .fixedSize(horizontal: false, vertical: true)
      }
      Spacer(minLength: 0)
      VStack(alignment: .trailing, spacing: ThemeSpacing.adapterLine) {
        ForEach(grant.plugins, id: \.identifier) { plugin in
          holder(plugin)
        }
      }
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeWindowColors.textSecondary)
    }
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .padding(.vertical, ThemeSpacing.pluginPermission)
    .frame(minHeight: ThemeSizes.settingsRow)
    .accessibilityElement(children: .combine)
  }

  private func title(of kind: PluginGrantKind) -> Text {
    switch kind {
    case .network: Text("Network")
    case .sending: Text("Sends data")
    case .token: Text("Token kept")
    case .sendingWithToken: Text("Sends data with its token")
    case .file: Text("Reads a file")
    case .folder: Text("Reads a folder")
    case .alerts: Text("Alerts")
    }
  }

  @ViewBuilder private func target(of grant: PluginGrant) -> some View {
    if grant.kind == .alerts {
      Text("Wakes at a time it sets and shows a short message")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
    } else {
      Text(verbatim: grant.target)
        .font(ThemeTypography.code)
        .foregroundStyle(ThemeWindowColors.textSecondary)
    }
  }

  private func holder(_ plugin: PluginHolder) -> Text {
    plugin.isEnabled ? Text(verbatim: plugin.displayName) : Text("\(plugin.displayName), off")
  }
}
