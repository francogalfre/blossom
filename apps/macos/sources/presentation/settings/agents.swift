import Bridge
import SwiftUI

struct AgentsPaneView: View {
  let model: SettingsModel

  var body: some View {
    SettingsPaneView(
      title: "Agents",
      sentence: "Blossom starts each agent with its command and shows what it is doing."
    ) {
      WindowButtonView(title: "Add agent", isPrimary: true) {
        model.beginAddingAgent()
      }
      .disabled(model.isAddingAgent)
      .opacity(model.isAddingAgent ? ThemeOpacity.disabled : ThemeOpacity.shown)
    } groups: {
      ScrollView {
        list
      }
      .scrollBounceBehavior(.basedOnSize)
      footer
    }
  }

  private var list: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.container, style: .continuous)

    return VStack(spacing: 0) {
      ForEach(model.adapters, id: \.identifier) { adapter in
        if adapter.identifier != model.adapters.first?.identifier {
          RowSeparatorView()
        }
        AgentRowView(model: model, adapter: adapter)
      }
      if model.isAddingAgent {
        if !model.adapters.isEmpty {
          RowSeparatorView()
        }
        AddingAgentView(model: model)
      } else if model.adapters.isEmpty {
        Text("No agents yet. Add one by its command.")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .frame(maxWidth: .infinity, alignment: .leading)
          .padding(.horizontal, ThemeSpacing.rowEdge)
          .frame(height: ThemeSizes.agentRow)
      }
    }
    .background(ThemeWindowColors.container, in: shape)
    .overlay(shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline))
  }

  private var footer: some View {
    HStack(spacing: ThemeSpacing.aboutLink) {
      Text("An agent reaches Blossom through an adapter, a command that speaks its protocol.")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
      Spacer(minLength: 0)
      Link(destination: SettingsLinks.adapterProtocol) {
        SettingsLinkLabel(title: "Write your own")
      }
      .buttonStyle(.plain)
      .focusEffectDisabled()
      Button {
        model.editConfiguration()
      } label: {
        SettingsLinkLabel(title: "Edit the configuration file")
      }
      .buttonStyle(.plain)
      .focusEffectDisabled()
    }
  }
}
