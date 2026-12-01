import Bridge
import SwiftUI

struct RequestNotesView: View {
  let description: RequestDescription
  let asksToScroll: Bool

  var body: some View {
    let notes = Self.notes(of: description, asksToScroll: asksToScroll)

    if !notes.isEmpty {
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        ForEach(notes, id: \.self) { note in
          Text(verbatim: note)
        }
      }
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeColors.textSecondary)
      .fixedSize(horizontal: false, vertical: true)
      .frame(maxWidth: .infinity, alignment: .leading)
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
      notes.append(String(localized: "More below. Allow waits until you scroll to the end."))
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
}
