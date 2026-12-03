import Bridge
import SwiftUI

struct ReplyChangesView: View {
  let changes: SessionChanges
  let canJump: Bool
  let jump: () -> Void

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
      Text("What changed")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityAddTraits(.isHeader)
      if !changes.files.isEmpty {
        ContentScrollView(
          rowCount: changes.files.count + (changes.unlisted > 0 ? 1 : 0),
          label: String(localized: "What changed"),
          scrollsWithKeys: false
        ) { index in
          if index < changes.files.count {
            file(changes.files[index])
          } else {
            Text("and \(Int(changes.unlisted)) more")
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.textTertiary)
              .padding(.horizontal, ThemeSpacing.codeHorizontal)
              .padding(.vertical, ThemeSpacing.changedFile)
          }
        }
      }
      HStack(spacing: ThemeSpacing.replyBlock) {
        ChangesTallyView(changes: changes)
        Spacer(minLength: ThemeSpacing.replyBlock)
        if canJump {
          Button(action: jump) {
            Image(systemName: ThemeSymbols.terminal)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.text)
              .frame(width: ThemeSizes.control, height: ThemeSizes.control)
              .overlay(
                RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)
                  .strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline)
              )
              .contentShape(Rectangle())
          }
          .buttonStyle(.pressing)
          .help(Text("Go to the terminal"))
          .accessibilityLabel(Text("Go to the terminal"))
        }
      }
    }
  }

  private func file(_ file: ChangedFile) -> some View {
    HStack(spacing: ThemeSpacing.keycapMeaning) {
      Text(verbatim: file.name)
        .font(ThemeTypography.code)
        .foregroundStyle(ThemeColors.text)
        .lineLimit(1)
        .truncationMode(.middle)
      Spacer(minLength: ThemeSpacing.changedFile)
      if let added = file.added, file.kind != .deleted {
        Text(verbatim: "+\(added)")
          .foregroundStyle(ThemeColors.addedLine)
      }
      if let removed = file.removed, file.kind != .added {
        Text(verbatim: "\u{2212}\(removed)")
          .foregroundStyle(ThemeColors.removedLine)
      }
      switch file.kind {
      case .added:
        Text("new").foregroundStyle(ThemeColors.textTertiary)
      case .deleted:
        Text("deleted").foregroundStyle(ThemeColors.textTertiary)
      case .modified:
        EmptyView()
      }
    }
    .font(ThemeTypography.label)
    .padding(.horizontal, ThemeSpacing.codeHorizontal)
    .padding(.vertical, ThemeSpacing.changedFile)
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text(verbatim: Self.spoken(file)))
  }

  static func spoken(_ file: ChangedFile) -> String {
    var parts = [file.name]
    if let added = file.added, let removed = file.removed {
      parts.append(String(localized: "\(Int(added)) lines added, \(Int(removed)) removed"))
    }
    switch file.kind {
    case .added: parts.append(String(localized: "new"))
    case .deleted: parts.append(String(localized: "deleted"))
    case .modified: break
    }
    return parts.joined(separator: ", ")
  }
}
