import Bridge
import SwiftUI

struct CatalogEntryView: View {
  let model: SettingsModel
  let entry: CatalogPlugin
  let isAdding: Bool
  let isBusy: Bool

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack(spacing: ThemeSpacing.adapterRowItem) {
        PluginTileView(tile: entry.tile, size: .settings)
          .accessibilityHidden(true)
        VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            Text(verbatim: name)
              .font(ThemeTypography.rowTitle)
              .foregroundStyle(ThemeWindowColors.text)
            Text(verbatim: entry.version)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeWindowColors.textTertiary)
          }
          Text(verbatim: entry.description)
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
      details
        .padding(
          .leading, ThemeSpacing.rowEdge + TileSize.settings.side + ThemeSpacing.adapterRowItem
        )
        .padding(.trailing, ThemeSpacing.rowEdge)
        .padding(.bottom, ThemeSpacing.rowEdge)
    }
  }

  @ViewBuilder private var action: some View {
    if isAdding {
      Text("Adding…")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize()
    } else {
      switch entry.standing {
      case .added:
        Text("Added")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize()
      case .available:
        WindowButtonView(title: "Add", isPrimary: false) {
          model.add(entry)
        }
        .disabled(isBusy)
        .accessibilityLabel("Add \(name)")
      case .replaces:
        WindowButtonView(title: "Replace", isPrimary: false) {
          model.add(entry)
        }
        .disabled(isBusy)
        .accessibilityLabel("Replace \(name) with this version")
      }
    }
  }

  private var details: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.pluginPermission) {
      if !entry.network.isEmpty {
        asked("Network, to these hosts", entry.network, sends: entry.sends)
      }
      ForEach(entry.tokens, id: \.self) { host in
        if entry.sendsWithToken.contains(host) {
          note(
            "Uses a token for \(host) that you keep in the Keychain, and sends data to it with that token"
          )
        } else {
          note("Uses a token for \(host) that you keep in the Keychain")
        }
      }
      if !entry.files.isEmpty {
        asked("Files, to read these paths", entry.files, sends: [])
      }
      if !entry.folders.isEmpty {
        asked("Folders you choose", entry.folders, sends: [])
      }
      if !entry.hidden.isEmpty {
        asked("Hidden paths it reads in them", entry.hidden, sends: [])
      }
      if !entry.settings.isEmpty {
        asked("Settings you fill in", entry.settings, sends: [])
      }
      if entry.asksForAlerts {
        alerts
      }
      if asksForNothing {
        note("Asks for nothing")
      }
      if canSendWhatItReads {
        note("With both, \(name) can send what it reads to these hosts.")
      }
      if case .replaces(
        let moreNetwork, let moreSends, let moreFiles, let moreFolders, let moreTokens,
        let moreSendsWithToken) = entry.standing
      {
        note("Replacing it turns it off and takes back what you granted.")
        if !(moreNetwork + moreFiles + moreFolders).isEmpty {
          asked("This version also asks for", moreNetwork + moreFiles + moreFolders, sends: [])
        }
        ForEach(moreSends, id: \.self) { host in
          note("This version also sends data to \(host)")
        }
        ForEach(moreTokens, id: \.self) { host in
          note("This version also uses a token for \(host)")
        }
        ForEach(moreSendsWithToken, id: \.self) { host in
          note("This version also sends data to \(host) with its token")
        }
      }
      HStack(spacing: ThemeSpacing.link) {
        battery
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
        Text(verbatim: Int64(clamping: entry.size).formatted(.byteCount(style: .file)))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .monospacedDigit()
        if let readme = URL(string: entry.readme) {
          Link(destination: readme) {
            SettingsLinkView(title: "README")
          }
          .buttonStyle(.plain)
          .focusEffectDisabled()
          .accessibilityLabel("Read the README of \(name)")
        }
      }
    }
  }

  private var alerts: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      Text("Alerts")
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.text)
      Text("Lets it wake at a time it sets and show a short message as a toast, at most 6 an hour.")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
    }
    .accessibilityElement(children: .combine)
  }

  private func asked(_ title: LocalizedStringKey, _ entries: [String], sends: [String])
    -> some View
  {
    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      Text(title)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.text)
      ForEach(entries, id: \.self) { value in
        Text(verbatim: value)
          .font(ThemeTypography.code)
          .foregroundStyle(ThemeWindowColors.textSecondary)
          .fixedSize(horizontal: false, vertical: true)
        if sends.contains(value) {
          Text("Sends data to \(value)")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
        }
      }
    }
    .accessibilityElement(children: .combine)
  }

  private func note(_ text: LocalizedStringKey) -> some View {
    Text(text)
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeWindowColors.textTertiary)
      .fixedSize(horizontal: false, vertical: true)
  }

  private var battery: Text {
    entry.hasPassed
      ? Text("Passed the checks every plugin passes")
      : Text("Did not pass the checks every plugin passes")
  }

  private var name: String {
    entry.tile.displayName
  }

  private var asksForNothing: Bool {
    entry.network.isEmpty && entry.files.isEmpty && entry.folders.isEmpty
      && entry.settings.isEmpty && !entry.asksForAlerts
  }

  private var canSendWhatItReads: Bool {
    !entry.network.isEmpty && (!entry.files.isEmpty || !entry.folders.isEmpty)
  }
}
