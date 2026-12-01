import Bridge
import SwiftUI

struct PeekView: View {
  let model: NotchModel
  let peek: Peek
  @State private var sessionsHeight: CGFloat = 0

  var body: some View {
    VStack(spacing: 0) {
      ScrollViewReader { list in
        ScrollView {
          sessions
            .onGeometryChange(for: CGFloat.self) { geometry in
              geometry.size.height
            } action: { height in
              sessionsHeight = height
            }
        }
        .scrollBounceBehavior(.basedOnSize)
        .frame(height: min(sessionsHeight, ThemeSizes.peekListLimit))
        .onChange(of: selectedIdentifier, initial: true) { _, identifier in
          if let identifier {
            list.scrollTo(identifier)
          }
        }
        .onChange(of: selectedIdentifier) { _, identifier in
          let rows = peek.groups.flatMap(\.rows)
          if let identifier, let selected = rows.first(where: { $0.identifier == identifier }) {
            SpokenAnnouncement.say(SpokenSelection.sentence(of: selected))
          }
        }
      }
      if !model.indicatingPlugins.isEmpty {
        PeekIndicatorsView(model: model)
      }
      FooterHintView(hint: "Opened by hovering the ear") {
        KeycapView(key: "↑↓", isOnPrimary: false)
        Text("move")
        KeycapView(key: "↩", isOnPrimary: false)
        Text("open")
        KeycapView(key: "esc", isOnPrimary: false)
        Text("close")
      }
    }
    .background {
      keys
    }

  }

  private var selectedIdentifier: String? {
    peek.groups.flatMap(\.rows).first(where: \.isSelected)?.identifier
  }

  private var sessions: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listGroup) {
      ForEach(peek.groups, id: \.agent.identifier) { group in
        PeekSessionsView(model: model, group: group)
      }
    }
    .padding(.vertical, ThemeSpacing.listVertical)
    .padding(.horizontal, ThemeSpacing.listHorizontal)
  }

  private var keys: some View {
    Group {
      Button("Select the next session") {
        model.selectNextSession()
      }
      .keyboardShortcut(.downArrow, modifiers: [])
      Button("Select the previous session") {
        model.selectPreviousSession()
      }
      .keyboardShortcut(.upArrow, modifiers: [])
      Button("Open the selected session") {
        model.openSelectedSession()
      }
      .keyboardShortcut(.return, modifiers: [])
    }
    .buttonStyle(.plain)
    .opacity(ThemeOpacity.hidden)
    .accessibilityHidden(true)
  }
}
