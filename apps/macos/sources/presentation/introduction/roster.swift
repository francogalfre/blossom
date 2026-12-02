import Bridge
import SwiftUI

struct IntroductionRosterView: View {
  let agents: [IntroducedAgent]
  let accent: Accent
  let mark: (_ agent: IntroducedAgent, _ isMarked: Bool, _ isChosenWithVoiceOver: Bool) -> Void
  let bringOwnAgent: () -> Void
  let proceed: (_ isChosenWithVoiceOver: Bool) -> Void
  @State private var rowsHeight: CGFloat = 0

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      ScrollView {
        VStack(spacing: ThemeSpacing.listRow) {
          ForEach(agents, id: \.tile.identifier) { agent in
            row(of: agent)
          }
        }
        .padding(.horizontal, ThemeSpacing.listHorizontal)
        .onGeometryChange(for: CGFloat.self) { geometry in
          geometry.size.height
        } action: { height in
          rowsHeight = height
        }
      }
      .scrollBounceBehavior(.basedOnSize)
      .frame(height: min(rowsHeight, ThemeSizes.introductionListLimit))
      .padding(.top, ThemeSpacing.introductionListTop)
      .padding(.bottom, ThemeSpacing.introductionListBottom)
      IntroductionFooterView {
        IntroductionLinkView(title: "Bring your own agent") { _ in
          bringOwnAgent()
        }
      } trailing: {
        IntroductionButtonView(
          title: "Continue",
          height: ThemeSizes.control,
          edge: ThemeSpacing.introductionFooterButtonEdge,
          action: proceed
        )
      }
    }
  }

  private func row(of agent: IntroducedAgent) -> some View {
    let isFound = agent.installation == .found

    return Button {
      if isFound {
        mark(agent, !agent.isMarked, false)
      }
    } label: {
      HStack(spacing: ThemeSpacing.introductionRowItem) {
        TileView(tile: agent.tile, size: .regular)
          .accessibilityHidden(true)
        VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
          Text(verbatim: agent.tile.displayName)
            .font(ThemeTypography.body)
            .foregroundStyle(isFound ? ThemeColors.text : ThemeColors.textSecondary)
          Text(finding(of: agent))
            .font(ThemeTypography.caption)
            .foregroundStyle(
              isFound
                ? AnyShapeStyle(ThemeColors.textSecondary) : AnyShapeStyle(ThemeColors.textTertiary)
            )
        }
        .lineLimit(1)
        Spacer(minLength: 0)
        CheckboxView(isChecked: agent.isMarked, accent: ThemeAccents.color(of: accent))
          .opacity(isFound ? ThemeOpacity.shown : ThemeOpacity.disabled)
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .frame(height: ThemeSizes.tallRow)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityRepresentation {
      Toggle(
        isOn: Binding(
          get: { agent.isMarked },
          set: { mark(agent, $0, true) }
        )
      ) {
        Text(verbatim: agent.tile.displayName)
      }
      .toggleStyle(.checkbox)
      .disabled(!isFound)
      .accessibilityValue(Text(finding(of: agent)))
    }
  }

  private func finding(of agent: IntroducedAgent) -> LocalizedStringKey {
    switch agent.installation {
    case .looking: "Looking on this Mac"
    case .found: "Found on this Mac"
    case .missing: "Not installed"
    }
  }
}
