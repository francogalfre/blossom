import Bridge
import SwiftUI

struct AgentsPaneView: View {
  let model: SettingsModel

  var body: some View {
    SettingsPaneView(
      title: "Agents",
      sentence: "Blossom launches every agent that is on and listens to what it reports."
    ) {
      WindowButtonView(title: "Add agent", isPrimary: true, symbol: ThemeSymbols.add) {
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
    .onAppear {
      model.inspectAgents()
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
      ForEach(Array(model.adapters.enumerated()), id: \.element.identifier) { index, adapter in
        if index > 0 {
          RowSeparatorView()
        }
        AdapterRowView(model: model, adapter: adapter)
          .id(adapter.identifier)
      }
      ForEach(Array(model.availableAdapters.enumerated()), id: \.element.tile.identifier) {
        index, available in
        if index > 0 || !model.adapters.isEmpty {
          RowSeparatorView()
        }
        AvailableAdapterRowView(model: model, available: available)
      }
      if model.adapters.isEmpty && model.availableAdapters.isEmpty {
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
      Text("An agent is any program that speaks the adapter protocol.")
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
