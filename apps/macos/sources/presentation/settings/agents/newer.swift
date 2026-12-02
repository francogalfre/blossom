import Bridge
import SwiftUI

struct InstalledAdapterView: View {
  let model: SettingsModel
  let adapter: InstalledAdapter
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
          origin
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
        .padding(.horizontal, ThemeSpacing.rowEdge)
        .padding(.bottom, ThemeSpacing.rowEdge)
    }
  }

  private var origin: Text {
    adapter.isIncluded
      ? Text("Comes with Blossom, for \(adapter.tool)")
      : Text("From the catalog, for \(adapter.tool)")
  }

  @ViewBuilder private var action: some View {
    if isInstalling {
      Text("Installing…")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize()
    } else if let trying = adapter.trying {
      Text("Starting \(trying)…")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize()
    } else if adapter.withdrawn != nil {
      Text("Withdrawn")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize()
    } else if let update = adapter.update {
      WindowButtonView(title: "Update", isPrimary: false) {
        model.install(update)
      }
      .disabled(isBusy || !update.canBeInstalled)
      .accessibilityLabel("Update \(adapter.displayName) to \(update.version)")
    }
  }

  private var details: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.pluginPermission) {
      if let reason = adapter.withdrawn {
        note(
          "Blossom's maintainer withdrew this version: \(reason) It is stopped and does not start.")
      }
      if let trying = adapter.trying {
        note(
          "Version \(trying) is installed beside \(adapter.version). Blossom keeps \(adapter.version) until \(trying) introduces itself, and goes back to it if \(trying) does not start."
        )
      }
      if adapter.hasChangedHooks {
        note(
          "The hooks of this version are not those of the one before. If you connected \(adapter.tool), press Repair in its row so its hooks match."
        )
      }
      if let update = adapter.update, adapter.trying == nil, adapter.withdrawn == nil {
        Text("Version \(update.version) replaces \(adapter.version)")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.text)
        if adapter.updateChangesHooks {
          note(
            "It brings other hooks. After the update, press Repair in its row so the hooks in its files match."
          )
        } else {
          note("Its hooks stay the same.")
        }
        note(
          "Blossom keeps \(adapter.version) until \(update.version) starts, and goes back to it if it does not."
        )
        AdapterFactsView(adapter: update)
      }
    }
  }

  private func note(_ text: LocalizedStringKey) -> some View {
    Text(text)
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeWindowColors.textTertiary)
      .fixedSize(horizontal: false, vertical: true)
  }
}
