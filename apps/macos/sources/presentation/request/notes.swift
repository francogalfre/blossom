import Bridge
import SwiftUI

struct RequestNotesView: View {
  let description: RequestDescription
  let asksToScroll: Bool
  let heldBackApprovalCount: Int
  @State private var isPointingOutTheEnd = false
  @State private var pointing: Task<Void, Never>?
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let notes = Self.notes(of: description, asksToScroll: asksToScroll)

    Group {
      if !notes.isEmpty {
        VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
          ForEach(notes, id: \.self) { note in
            Text(verbatim: note)
              .foregroundStyle(
                isPointingOutTheEnd && note == Self.moreBelow
                  ? ThemeColors.text : ThemeColors.textSecondary
              )
          }
        }
        .font(ThemeTypography.caption)
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: .infinity, alignment: .leading)
      }
    }
    .onChange(of: heldBackApprovalCount) {
      pointOutTheEnd()
    }
  }

  static func notes(of description: RequestDescription, asksToScroll: Bool) -> [String] {
    var notes: [String] = []
    if description.isCut {
      notes.append(
        String(
          localized: "Too long to show whole, so it cannot be allowed here. Answer it in the agent."
        )
      )
    }
    if asksToScroll && !description.isCut {
      notes.append(moreBelow)
    }
    if description.hasMarks {
      notes.append(
        String(
          localized:
            "A shaded code stands for a character that would not show. An underlined letter may not be what it looks like."
        )
      )
    }
    return notes
  }

  private static var moreBelow: String {
    String(localized: "More below. Allow waits until you scroll to the end.")
  }

  private func pointOutTheEnd() {
    SpokenAnnouncement.say(Self.moreBelow)
    withAnimation(ThemeMotion.pointedOutNote(reduceMotion: reduceMotion)) {
      isPointingOutTheEnd = true
    }
    pointing?.cancel()
    pointing = Task {
      try? await Task.sleep(for: .seconds(ThemeMotion.pointedOutNoteHold))
      guard !Task.isCancelled else { return }
      withAnimation(ThemeMotion.pointedOutNote(reduceMotion: reduceMotion)) {
        isPointingOutTheEnd = false
      }
    }
  }
}
