import Bridge
import SwiftUI

struct PeekView: View {
  let model: NotchModel
  let peek: Peek
  @State private var sessionsHeight: CGFloat = 0

  var body: some View {
    VStack(spacing: 0) {
      PeekGroupingView(model: model)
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
      footer
    }
    .background {
      if !model.isRenaming {
        keys
      }
    }
  }

  private var selected: PeekSelected? {
    PeekSelected.find(in: peek)
  }

  @ViewBuilder private var footer: some View {
    if model.isRenaming {
      FooterHintView(hint: "Typing a name") {
        KeycapView(key: "↩", isOnPrimary: false)
        Text("save")
        KeycapView(key: "esc", isOnPrimary: false)
        Text("cancel")
      }
    } else {
      FooterHintView(hint: nil) {
        KeycapView(key: "↑↓", isOnPrimary: false)
        Text("move")
        KeycapView(key: "↩", isOnPrimary: false)
        Text("open")
        if selected?.isASession == true {
          KeycapView(key: "R", isOnPrimary: false)
          Text("rename")
        }
        if peek.offersANewSession {
          KeycapView(key: "N", isOnPrimary: false)
          Text("new")
        }
        KeycapView(key: "G", isOnPrimary: false)
        Text("group")
        KeycapView(key: "esc", isOnPrimary: false)
        Text("close")
      }
    }
  }

  private var sessions: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listGroup) {
      switch peek.listing {
      case .agents(let groups):
        ForEach(groups, id: \.agent.identifier) { group in
          PeekSessionsView(model: model, group: group)
        }
      case .projects(let projects, let limits):
        ForEach(limits, id: \.agent.identifier) { line in
          AgentPlanLimitsView(line: line)
        }
        ForEach(projects, id: \.name) { project in
          PeekProjectView(model: model, project: project)
        }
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
