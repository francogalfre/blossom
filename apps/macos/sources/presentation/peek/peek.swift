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
        .onChange(of: selectedIdentifier) { _, identifier in
          if let identifier {
            list.scrollTo(identifier)
          }
        }
      }
      FooterHintView(hint: "Opened by hovering the ear") {
        KeycapView(key: "↑↓", isOnPrimary: false)
        Text("move")
        KeycapView(key: "↩", isOnPrimary: false)
        Text("open")
      }
    }
    .background {
      keys
    }
    .onGeometryChange(for: CGFloat.self) { geometry in
      geometry.size.height
    } action: { height in
      model.peekHeight = height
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
