import Bridge
import SwiftUI

struct MenuView: View {
  let model: NotchModel
  let menu: EarMenu
  @State private var selection: MenuChoice?

  var body: some View {
    VStack(spacing: ThemeSpacing.listRow) {
      MenuEntryView(label: "Settings", accent: shownSelection == .settings ? model.accent : nil) {
        choose(.settings)
      } trailing: {
        KeycapView(key: "⌘,", isOnPrimary: false)
      }
      MenuEntryView(
        label: "Dismiss finished sessions",
        accent: shownSelection == .dismissal ? model.accent : nil
      ) {
        choose(.dismissal)
      } trailing: {
        Text("\(Int(menu.dismissibleCount))")
          .font(ThemeTypography.label)
          .foregroundStyle(ThemeColors.textSecondary)
      }
      .disabled(menu.dismissibleCount == 0)
      .opacity(menu.dismissibleCount == 0 ? ThemeOpacity.disabled : ThemeOpacity.shown)
      MenuEntryView(
        label: "Hide until something needs you",
        accent: shownSelection == .hiding ? model.accent : nil
      ) {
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
      MenuEntryView(label: "Quit Blossom", accent: shownSelection == .quitting ? model.accent : nil)
      {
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

  private var shownSelection: MenuChoice? {
    selection.flatMap { choices.contains($0) ? $0 : nil }
  }

  private var choices: [MenuChoice] {
    MenuChoice.allCases.filter { $0 != .dismissal || menu.dismissibleCount > 0 }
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
    let next = selection.flatMap(choices.firstIndex).map { $0 + step } ?? choices.startIndex
    selection = choices[min(max(next, choices.startIndex), choices.endIndex - 1)]
  }

  private func choose(_ choice: MenuChoice) {
    guard choices.contains(choice) else { return }
    switch choice {
    case .settings: model.openSettings()
    case .dismissal: model.dismissFinishedSessions()
    case .hiding: model.hideUntilNeeded(!menu.hidesUntilNeeded)
    case .quitting: model.quit()
    }
    model.closeMenu()
  }
}
