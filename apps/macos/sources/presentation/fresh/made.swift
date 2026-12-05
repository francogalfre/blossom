import Bridge
import Foundation
import SwiftUI

struct MadeWorktreesView: View {
  let model: NotchModel
  let made: [ShownMadeWorktree]
  let removed: RemovedWorktree?

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      Text("Worktrees Blossom made")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .padding(.horizontal, ThemeSpacing.listRowEdge)
        .padding(.top, ThemeSpacing.replyBlock)
        .accessibilityAddTraits(.isHeader)
      ForEach(made, id: \.path) { worktree in
        row(for: worktree)
      }
      if let removed {
        Text(verbatim: Self.sentence(of: removed))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .fixedSize(horizontal: false, vertical: true)
          .padding(.horizontal, ThemeSpacing.listRowEdge)
      }
    }
    .task(id: made.first(where: { model.isRemovalAsked(of: $0) })?.path) {
      guard made.contains(where: { model.isRemovalAsked(of: $0) }) else { return }
      try? await Task.sleep(for: .seconds(ThemeMotion.stopConfirmation))
      guard !Task.isCancelled else { return }
      model.forgetRemoval()
    }
  }

  private func row(for worktree: ShownMadeWorktree) -> some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      Button {
        model.choose(worktree)
      } label: {
        VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
          Text(verbatim: worktree.name)
            .font(ThemeTypography.rowTitle)
            .foregroundStyle(ThemeColors.text)
          Text(verbatim: Self.detail(of: worktree))
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .truncationMode(.middle)
        }
        .lineLimit(1)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, ThemeSpacing.folderRowVertical)
        .padding(.leading, ThemeSpacing.listRowEdge)
        .contentShape(Rectangle())
      }
      .buttonStyle(.pressing)
      .accessibilityHint(Text("Chooses it as the folder of a new session"))
      state(of: worktree)
        .padding(.trailing, ThemeSpacing.listRowEdge)
    }
  }

  @ViewBuilder
  private func state(of worktree: ShownMadeWorktree) -> some View {
    if case .removable = worktree.check, !worktree.isInUse {
      Button {
        model.remove(worktree)
      } label: {
        Text(model.isRemovalAsked(of: worktree) ? "Press again to remove" : "Remove")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.text)
          .contentShape(Rectangle())
      }
      .buttonStyle(.pressing)
      .accessibilityLabel(Text("Remove \(worktree.name)"))
      .accessibilityHint(Text("Removes the folder and a merged branch after a second press"))
    } else {
      Text(verbatim: Self.state(of: worktree))
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textTertiary)
        .lineLimit(1)
        .help(Text(verbatim: Self.state(of: worktree)))
    }
  }

  static func detail(of worktree: ShownMadeWorktree) -> String {
    worktree.repository + " · " + (worktree.path as NSString).abbreviatingWithTildeInPath
  }

  static func state(of worktree: ShownMadeWorktree) -> String {
    if worktree.isInUse {
      return String(localized: "A session works in it")
    }
    switch worktree.check {
    case .checking, .removable: return String(localized: "Checking…")
    case .removing: return String(localized: "Removing…")
    case .kept(.changes): return String(localized: "Kept: uncommitted changes")
    case .kept(.stash): return String(localized: "Kept: a stash")
    case .kept(.commits(let count)):
      return String(localized: "Kept: \(Int(count)) commits only here")
    case .kept(.locked): return String(localized: "Kept: locked")
    case .kept(.submodules): return String(localized: "Kept: it has submodules")
    case .unreadable(let fault): return GitSentences.sentence(of: fault)
    }
  }

  static func sentence(of removed: RemovedWorktree) -> String {
    removed.isBranchKept
      ? String(localized: "Removed \(removed.name). Its branch \(removed.branch) stays.")
      : String(localized: "Removed \(removed.name) and its branch.")
  }
}
