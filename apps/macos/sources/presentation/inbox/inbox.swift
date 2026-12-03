import Bridge
import SwiftUI

struct InboxView: View {
  let model: NotchModel
  let inbox: Inbox
  @State private var rowsHeight: CGFloat = 0

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      ScrollViewReader { list in
        ScrollView {
          rows
            .onGeometryChange(for: CGFloat.self) { geometry in
              geometry.size.height
            } action: { height in
              rowsHeight = height
            }
        }
        .scrollBounceBehavior(.basedOnSize)
        .frame(height: min(rowsHeight, ThemeSizes.peekListLimit))
        .onChange(of: selected?.subject, initial: true) { _, subject in
          if let subject {
            list.scrollTo(subject)
          }
        }
        .onChange(of: selected?.subject) {
          if let selected {
            SpokenAnnouncement.say(InboxWords.spoken(of: selected))
          }
        }
      }
      if inbox.workingCount > 0 {
        Text(Self.working(inbox.workingCount))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .padding(.horizontal, ThemeSpacing.panelEdge)
          .padding(.bottom, ThemeSpacing.inboxWorkingBottom)
      }
      footer
    }
    .background {
      keys
    }
  }

  private static func working(_ count: UInt32) -> String {
    count == 1
      ? String(localized: "One session works without you. Peek lists it.")
      : String(localized: "\(Int(count)) sessions work without you. Peek lists them.")
  }

  private var selected: InboxRow? {
    inbox.rows.first(where: \.isSelected)
  }

  private var rows: some View {
    VStack(spacing: ThemeSpacing.inboxRow) {
      ForEach(inbox.rows, id: \.subject) { row in
        InboxRowView(model: model, row: row)
          .id(row.subject)
      }
    }
    .padding(.vertical, ThemeSpacing.inboxListVertical)
    .padding(.horizontal, ThemeSpacing.inboxListHorizontal)
  }

  private var footer: some View {
    FooterHintView(hint: "Oldest last") {
      KeycapView(key: "↑↓", isOnPrimary: false)
      Text("move")
      KeycapView(key: "↩", isOnPrimary: false)
      Text("open")
      Button {
        model.putAsideTheSelectedRow()
      } label: {
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          KeycapView(key: "⌫", isOnPrimary: false)
          Text("later")
        }
        .contentShape(Rectangle())
      }
      Button {
        model.stepBack()
      } label: {
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          KeycapView(key: "esc", isOnPrimary: false)
          Text("close")
        }
        .contentShape(Rectangle())
      }
    }
    .buttonStyle(.plain)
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
