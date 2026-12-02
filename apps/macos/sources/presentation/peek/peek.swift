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
        .onChange(of: selected?.anchor, initial: true) { _, anchor in
          if let anchor {
            list.scrollTo(anchor)
          }
        }
        .onChange(of: selected?.anchor) {
          if let selected {
            SpokenAnnouncement.say(selected.sentence)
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

  private var selected: PeekSelected? {
    PeekSelected.find(in: peek)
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
      Button("Select the next row") {
        model.selectNextRow()
      }
      .keyboardShortcut(.downArrow, modifiers: [])
      Button("Select the previous row") {
        model.selectPreviousRow()
      }
      .keyboardShortcut(.upArrow, modifiers: [])
      Button("Choose the selected row") {
        model.chooseSelectedRow()
      }
      .keyboardShortcut(.return, modifiers: [])
    }
    .buttonStyle(.plain)
    .opacity(ThemeOpacity.hidden)
    .accessibilityHidden(true)
  }
}
