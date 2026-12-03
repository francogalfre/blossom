import Bridge
import SwiftUI

struct ActingSwitchView: View {
  let model: SettingsModel
  let agent: ActingAgent

  var body: some View {
    HStack(spacing: ThemeSpacing.adapterRowItem) {
      VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
        Text("Let Blossom act on the sessions of \(agent.displayName)")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.text)
        Text(
          "Blossom sends what you type in the notch to \(agent.displayName), and can stop its turn. \(agent.displayName) still asks you before what it asked before."
        )
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      }
      .accessibilityElement(children: .combine)
      Spacer(minLength: 0)
      SwitchView(
        label: Text("Let Blossom act on the sessions of \(agent.displayName)"),
        isOn: Binding(
          get: { agent.isAllowed },
          set: { model.allowActing(agent, isAllowed: $0) }
        )
      )
    }
    .modifier(AdapterInset())
  }
}
