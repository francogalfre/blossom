import Bridge
import SwiftUI

struct NewSessionStartersView: View {
  let model: NotchModel
  let agents: [OfferedAgent]

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
      Text("Agent")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      FlowLayout(spacing: ThemeSpacing.chipItem) {
        ForEach(agents, id: \.tile.identifier) { agent in
          button(for: agent)
        }
      }
      .accessibilityElement(children: .contain)
      .accessibilityLabel(Text("Agent"))
    }
  }

  private func button(for agent: OfferedAgent) -> some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    return Button {
      model.choose(agent)
    } label: {
      HStack(spacing: ThemeSpacing.chipItem) {
        TileView(tile: agent.tile, size: .regular)
          .accessibilityHidden(true)
        Text(verbatim: agent.tile.displayName)
          .font(ThemeTypography.button)
          .foregroundStyle(ThemeColors.text)
          .lineLimit(1)
      }
      .padding(.vertical, ThemeSpacing.agentChoiceVertical)
      .padding(.leading, ThemeSpacing.agentChoiceLeading)
      .padding(.trailing, ThemeSpacing.agentChoiceTrailing)
      .background(ThemeColors.raised, in: shape)
      .overlay {
        if agent.isChosen {
          shape.strokeBorder(
            ThemeAccents.color(of: model.accent), lineWidth: ThemeSizes.fieldBorder)
        }
      }
      .contentShape(shape)
    }
    .buttonStyle(.pressing)
    .accessibilityAddTraits(agent.isChosen ? .isSelected : [])
  }
}
