import Bridge
import SwiftUI

struct PluginRowView: View {
  let model: SettingsModel
  let plugin: Plugin

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack(spacing: ThemeSpacing.adapterRowItem) {
        tile
          .accessibilityHidden(true)
        HStack(spacing: ThemeSpacing.adapterRowItem) {
          VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
            Text(verbatim: name)
              .font(ThemeTypography.rowTitle)
              .foregroundStyle(ThemeWindowColors.text)
            if let asks {
              Text(asks)
                .font(ThemeTypography.caption)
                .foregroundStyle(ThemeWindowColors.textTertiary)
            }
          }
          .lineLimit(1)
          Spacer(minLength: 0)
          PluginConditionView(plugin: plugin)
        }
        .accessibilityElement(children: .combine)
        if canBeRemoved {
          WindowButtonView(title: "Remove", isPrimary: false) {
            model.removePlugin(plugin)
          }
          .accessibilityLabel("Remove \(name)")
        }
        if !isFailed, plugin.revocation == nil {
          SwitchView(
            label: Text(verbatim: name),
            isOn: Binding(
              get: { plugin.isEnabled },
              set: { model.switchPlugin(plugin, isOn: $0) }
            )
          )
        }
      }
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .frame(height: ThemeSizes.pluginRow)
      if plugin.revocation == nil,
        !plugin.permissions.isEmpty || !plugin.folders.isEmpty || !plugin.settings.isEmpty
          || !plugin.credentials.isEmpty || plugin.keptLength > 0
      {
        permissions
      }
      if let revocation = plugin.revocation {
        VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
          Text("Withdrawn from the catalog. It stays off until you remove it.")
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeWindowColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
          Text(verbatim: revocation)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textTertiary)
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityLabel(Text("The catalog said: \(revocation)"))
        }
        .padding(.horizontal, ThemeSpacing.rowEdge)
        .padding(.bottom, ThemeSpacing.rowEdge)
      }
      if let failure {
        PluginFailureView(failure: failure)
          .padding(.horizontal, ThemeSpacing.rowEdge)
          .padding(.bottom, ThemeSpacing.rowEdge)
      }
    }
  }

  private var permissions: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.pluginPermission) {
      ForEach(plugin.permissions, id: \.capability) { permission in
        PluginPermissionView(model: model, plugin: plugin, name: name, permission: permission)
      }
      if plugin.permissions.contains(where: { $0.capability == .sendingWithCredential }) {
        Text(
          "With sending with its token on, \(name) can do on these hosts everything its token allows, including changing or deleting data, and it reads whatever they answer. Turn it on only if you trust this plugin, and use a read-only token."
        )
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      }
      ForEach(plugin.credentials, id: \.host) { credential in
        PluginCredentialView(model: model, plugin: plugin, name: name, credential: credential)
      }
      ForEach(plugin.folders, id: \.name) { folder in
        PluginFolderView(model: model, plugin: plugin, name: name, folder: folder)
      }
      ForEach(plugin.settings, id: \.key) { setting in
        PluginSettingView(model: model, plugin: plugin, name: name, setting: setting)
      }
      if !plugin.settings.isEmpty, plugin.permissions.contains(where: { $0.capability == .network })
      {
        Text("\(name) can send what you type here to these hosts.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
      }
      if canSendWhatItReads {
        Text("With both, \(name) can send what it reads to these hosts.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
      }
      if plugin.keptLength > 0 {
        Text(
          "Keeps \(Int64(clamping: plugin.keptLength).formatted(.byteCount(style: .file))) of its own, removed with it"
        )
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
        .fixedSize(horizontal: false, vertical: true)
      }
    }
    .padding(.leading, ThemeSpacing.rowEdge + TileSize.settings.side + ThemeSpacing.adapterRowItem)
    .padding(.trailing, ThemeSpacing.rowEdge)
    .padding(.bottom, ThemeSpacing.rowEdge)
  }

  @ViewBuilder private var tile: some View {
    if let description {
      PluginTileView(tile: description.tile, size: .settings)
        .opacity(plugin.isEnabled ? ThemeOpacity.shown : ThemeOpacity.disabled)
    } else {
      RoundedRectangle(cornerRadius: TileSize.settings.radius, style: .continuous)
        .strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        .frame(width: TileSize.settings.side, height: TileSize.settings.side)
    }
  }

  private var description: PluginDescription? {
    guard case .loaded(let description) = plugin.status else { return nil }
    return description
  }

  private var name: String {
    description?.tile.displayName ?? plugin.identifier
  }

  private var isFailed: Bool {
    if case .failed = plugin.status { return true }
    return false
  }

  private var canBeRemoved: Bool {
    isFailed || !plugin.isEnabled || plugin.revocation != nil
  }

  private var failure: PluginFailure? {
    switch plugin.status {
    case .failed(let failure): failure
    case .loaded: plugin.isEnabled ? plugin.unavailability : nil
    case .loading: nil
    }
  }

  private var canSendWhatItReads: Bool {
    let capabilities = Set(plugin.permissions.map(\.capability))
    return capabilities.contains(.network)
      && (capabilities.contains(.files) || !plugin.folders.isEmpty)
  }

  private var asks: LocalizedStringKey? {
    guard description != nil else { return nil }
    let capabilities = Set(plugin.permissions.map(\.capability))
    let readsFiles = capabilities.contains(.files) || !plugin.folders.isEmpty
    return switch (capabilities.contains(.network), readsFiles, capabilities.contains(.alerts)) {
    case (true, true, false): "Asks for the network and to read files"
    case (true, false, false): "Asks for the network"
    case (false, true, false): "Asks to read files"
    case (false, false, false): "Asks for nothing"
    case (true, true, true): "Asks for the network, to read files and for alerts"
    case (true, false, true): "Asks for the network and for alerts"
    case (false, true, true): "Asks to read files and for alerts"
    case (false, false, true): "Asks for alerts"
    }
  }
}
