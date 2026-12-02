import Bridge
import SwiftUI

struct AgentsPaneView: View {
  let model: SettingsModel

  var body: some View {
    SettingsPaneView(
      title: "Agents",
      sentence: "Blossom runs the adapter of each agent and shows what it is doing."
    ) {
      WindowButtonView(title: "Add agent", isPrimary: true) {
        model.beginAddingAdapter()
      }
      .disabled(model.isAddingAdapter)
      .opacity(model.isAddingAdapter ? ThemeOpacity.disabled : ThemeOpacity.shown)
    } groups: {
      ViewThatFits(in: .vertical) {
        content
        ScrollViewReader { reader in
          ScrollView {
            content
          }
          .onChange(of: model.adapters.last?.identifier) { _, last in
            if let last {
              reader.scrollTo(last)
            }
          }
        }
      }
      if model.isAddingAdapter {
        AddingAdapterView(model: model)
          .modifier(SettingsContainer())
      }
      Spacer(minLength: 0)
      footer
    }
  }

  private var content: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.paneBlock) {
      list
      AdapterCatalogView(model: model)
    }
  }

  private var list: some View {
    VStack(spacing: 0) {
      ForEach(model.adapters, id: \.identifier) { adapter in
        if adapter.identifier != model.adapters.first?.identifier {
          RowSeparatorView()
        }
        AdapterRowView(model: model, adapter: adapter)
          .id(adapter.identifier)
      }
      if model.adapters.isEmpty {
        Text("No agents yet. Add one by the command of its adapter.")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .frame(maxWidth: .infinity, alignment: .leading)
          .padding(.horizontal, ThemeSpacing.rowEdge)
          .frame(height: ThemeSizes.adapterRow)
      }
    }
    .modifier(SettingsContainer())
  }

  private var footer: some View {
    HStack(spacing: ThemeSpacing.link) {
      Text(
        "An agent is a coding tool Blossom watches through an adapter, a command that speaks the Blossom protocol."
      )
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeWindowColors.textTertiary)
      Spacer(minLength: 0)
      Link(destination: SettingsLinks.adapterProtocol) {
        SettingsLinkView(title: "Write your own")
      }
      .buttonStyle(.plain)
      .focusEffectDisabled()
      .accessibilityLabel("Write your own adapter")
      Button {
        model.editConfiguration()
      } label: {
        SettingsLinkView(title: "Edit the configuration file")
      }
      .buttonStyle(.plain)
      .focusEffectDisabled()
    }
  }
}
