import Bridge
import SwiftUI

struct MenuView: View {
  let model: NotchModel
  let menu: EarMenu
  @State private var selection: MenuChoice?

  var body: some View {
    VStack(spacing: ThemeSpacing.listRow) {
      MenuEntryView(label: "Settings", isSelected: selection == .settings) {
        choose(.settings)
      } trailing: {
        KeycapView(key: "⌘,", isOnPrimary: false)
      }
      MenuEntryView(label: "Dismiss finished sessions", isSelected: selection == .dismissal) {
        choose(.dismissal)
      } trailing: {
        Text("\(Int(menu.finishedCount))")
          .font(ThemeTypography.label)
          .foregroundStyle(ThemeColors.textSecondary)
      }
      .disabled(menu.finishedCount == 0)
      .opacity(menu.finishedCount == 0 ? ThemeOpacity.disabled : ThemeOpacity.shown)
      MenuEntryView(label: "Hide until something needs you", isSelected: selection == .hiding) {
        choose(.hiding)
      } trailing: {
        if menu.hidesUntilNeeded {
          Image(systemName: ThemeSymbols.check)
            .font(ThemeTypography.label)
            .foregroundStyle(ThemeColors.text)
            .accessibilityLabel(Text("On"))
        }
      }
      HairlineView()
        .padding(.vertical, ThemeSpacing.listRow)
      MenuEntryView(label: "Quit Blossom", isSelected: selection == .quitting) {
        choose(.quitting)
      } trailing: {
        EmptyView()
      }
    }
    .padding(.vertical, ThemeSpacing.listVertical)
    .padding(.horizontal, ThemeSpacing.listHorizontal)
    .background {
      keys
    }
  }

  private var choices: [MenuChoice] {
    MenuChoice.allCases.filter { $0 != .dismissal || menu.finishedCount > 0 }
  }

  private var keys: some View {
    Group {
      Button("Select the next item") {
        select(by: 1)
      }
      .keyboardShortcut(.downArrow, modifiers: [])
      Button("Select the previous item") {
        select(by: -1)
      }
      .keyboardShortcut(.upArrow, modifiers: [])
      Button("Choose the selected item") {
        if let selection {
          choose(selection)
        }
      }
      .keyboardShortcut(.return, modifiers: [])
      Button("Close the menu") {
        model.closeMenu()
      }
      .keyboardShortcut(.cancelAction)
    }
    .buttonStyle(.plain)
    .opacity(ThemeOpacity.hidden)
    .accessibilityHidden(true)
  }

  private func select(by step: Int) {
    let position = selection.flatMap(choices.firstIndex)
    let next = position.map { $0 + step } ?? (step > 0 ? choices.startIndex : choices.endIndex - 1)
    selection = choices[min(max(next, choices.startIndex), choices.endIndex - 1)]
  }

  private func choose(_ choice: MenuChoice) {
    switch choice {
    case .settings: model.openSettings()
    case .dismissal: model.dismissFinishedSessions()
    case .hiding: model.hideUntilNeeded(!menu.hidesUntilNeeded)
    case .quitting: model.quit()
    }
    model.closeMenu()
  }
}
