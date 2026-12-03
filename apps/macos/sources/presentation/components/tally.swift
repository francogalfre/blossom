import Bridge
import SwiftUI

struct ChangesTallyView: View {
  let changes: SessionChanges

  var body: some View {
    parts
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeColors.textSecondary)
      .lineLimit(1)
      .accessibilityLabel(Text(verbatim: Self.spoken(changes)))
  }

  static func spoken(_ changes: SessionChanges) -> String {
    var parts: [String] = []
    if changes.fileCount > 0 {
      parts.append(String(localized: "\(Int(changes.fileCount)) files"))
      parts.append(
        String(localized: "\(Int(changes.added)) lines added, \(Int(changes.removed)) removed"))
      parts.append(String(localized: "not committed"))
    }
    if changes.commits > 0 {
      parts.append(String(localized: "\(Int(changes.commits)) new commits"))
    }
    return parts.joined(separator: ", ")
  }

  private var parts: Text {
    let separator = Text(verbatim: " · ")
    var text: Text?
    if changes.fileCount > 0 {
      let files = Text("\(Int(changes.fileCount)) files")
      let added = Text(verbatim: "+\(changes.added)").foregroundStyle(ThemeColors.addedLine)
      let removed = Text(verbatim: "\u{2212}\(changes.removed)")
        .foregroundStyle(ThemeColors.removedLine)
      text =
        files + separator + added + Text(verbatim: " ") + removed + separator
        + Text("not committed")
    }
    if changes.commits > 0 {
      let commits = Text("\(Int(changes.commits)) new commits")
      text = text.map { $0 + separator + commits } ?? commits
    }
    return text ?? Text(verbatim: "")
  }
}
