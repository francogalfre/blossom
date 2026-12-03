import Bridge
import SwiftUI

struct ChangedFileView: View {
  let change: FileChange
  let isFolded: Bool
  let toggle: () -> Void

  var body: some View {
    Button(action: toggle) {
      HStack(spacing: ThemeSpacing.keycapMeaning) {
        Image(systemName: isFolded ? ThemeSymbols.foldedFile : ThemeSymbols.unfoldedFile)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textTertiary)
        Text(verbatim: change.fileName)
          .font(ThemeTypography.code)
          .foregroundStyle(ThemeColors.text)
          .lineLimit(1)
          .truncationMode(.middle)
        if change.isNew {
          Text("new")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textTertiary)
        }
        Spacer(minLength: ThemeSpacing.changedFile)
        Text(verbatim: "+\(change.addedCount)")
          .foregroundStyle(ThemeColors.addedLine)
        Text(verbatim: "\u{2212}\(change.removedCount)")
          .foregroundStyle(ThemeColors.removedLine)
      }
      .font(ThemeTypography.label)
      .padding(.horizontal, ThemeSpacing.codeHorizontal)
      .padding(.vertical, ThemeSpacing.changedFile)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityLabel(Self.spoken(change))
    .accessibilityValue(isFolded ? Text("Folded") : Text("Unfolded"))
    .accessibilityHint(Text("Folds or unfolds its lines"))
  }

  static func spoken(_ change: FileChange) -> String {
    let counts = String(
      localized: "\(Int(change.addedCount)) lines added, \(Int(change.removedCount)) removed"
    )
    let name = change.isNew ? String(localized: "\(change.fileName), new") : change.fileName
    return SpokenAnnouncement.sentence(name, counts)
  }
}
