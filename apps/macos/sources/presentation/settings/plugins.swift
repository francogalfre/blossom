import Bridge
import SwiftUI

struct PluginsPaneView: View {
  let model: SettingsModel

  var body: some View {
    SettingsPaneView(
      title: "Plugins",
      sentence: "Blossom draws what each plugin describes, and asks it only when you do something."
    ) {
      WindowButtonView(title: "Add plugin", isPrimary: true) {
        model.addPlugin()
      }
    } groups: {
      ViewThatFits(in: .vertical) {
        content
        ScrollViewReader { reader in
          ScrollView {
            content
          }
          .onChange(of: model.plugins.map(\.identifier)) { previous, identifiers in
            if let added = identifiers.first(where: { !previous.contains($0) }) {
              reader.scrollTo(added)
            }
          }
        }
      }
      Spacer(minLength: 0)
      footer
    }
  }

  private var content: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.paneBlock) {
      list
      if let rejection = model.pluginRejection {
        PluginRejectionView(rejection: rejection)
          .modifier(SettingsContainer())
      }
      if !model.pluginGrants.isEmpty {
        PluginGrantsView(grants: model.pluginGrants)
      }
      PluginCatalogView(model: model)
    }
  }

  private var list: some View {
    VStack(spacing: 0) {
      ForEach(model.plugins, id: \.identifier) { plugin in
        if plugin.identifier != model.plugins.first?.identifier {
          RowSeparatorView()
        }
        PluginRowView(model: model, plugin: plugin)
          .id(plugin.identifier)
      }
      if model.plugins.isEmpty {
        Text("No plugins yet. Add one from the catalog or from its .wasm or .js file.")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .frame(maxWidth: .infinity, alignment: .leading)
          .padding(.horizontal, ThemeSpacing.rowEdge)
          .frame(height: ThemeSizes.pluginRow)
      }
    }
    .modifier(SettingsContainer())
  }

  private var footer: some View {
    HStack(spacing: ThemeSpacing.link) {
      Text(
        "A plugin adds an indicator, commands or a panel. It reaches the network or your files only once you turn that on."
      )
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeWindowColors.textTertiary)
      Spacer(minLength: 0)
      Link(destination: SettingsLinks.plugins) {
        SettingsLinkView(title: "Write your own")
      }
      .buttonStyle(.plain)
      .focusEffectDisabled()
      .accessibilityLabel("Write your own plugin")
    }
  }
}
