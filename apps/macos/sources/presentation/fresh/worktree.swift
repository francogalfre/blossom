import Bridge
import Foundation
import SwiftUI

struct NewSessionWorktreeView: View {
  private static let shortCommitLength = 7

  let model: NotchModel
  let form: ShownNewSession

  var body: some View {
    switch form.inspection {
    case .offered(let branch, let commit, let hasChanges, let hasSubmodules):
      if form.workPlace == .newWorktree {
        VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
          name
          VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
            Text(
              verbatim: Self.base(
                of: model.worktreeNaming, branch: branch, commit: commit, in: form.worktreePlace)
            )
            .lineLimit(1)
            .truncationMode(.middle)
            if form.refusal == nil, form.worktreeFailure == nil {
              Text(verbatim: Self.behind(hasChanges: hasChanges, hasSubmodules: hasSubmodules))
                .fixedSize(horizontal: false, vertical: true)
            }
          }
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .accessibilityElement(children: .combine)
        }
      }
    case .bare, .unborn, .midway, .unreadable:
      if let reason = Self.reason(of: form.inspection) {
        Text(verbatim: reason)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .fixedSize(horizontal: false, vertical: true)
      }
    case .notARepository, nil:
      EmptyView()
    }
  }

  private var name: some View {
    let label = String(localized: "Name of the worktree")
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.field, style: .continuous)

    return HStack(spacing: ThemeSpacing.rowItem) {
      Text("Branch")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      HStack(spacing: 0) {
        if let naming = model.worktreeNaming {
          Text(verbatim: String(naming.branch.dropLast(naming.name.count)))
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeColors.textTertiary)
            .accessibilityHidden(true)
        }
        LineFieldView(
          text: model.worktreeNameDraft,
          placeholder: model.worktreeNaming?.name ?? "",
          label: label,
          font: ThemeTypography.typing,
          isFocusedWhenShown: false,
          change: { model.typeWorktreeName($0) },
          selectNext: {},
          selectPrevious: {},
          submit: { _ = model.startNewSession() },
          close: { model.stepBack() }
        )
      }
      .padding(.horizontal, ThemeSpacing.worktreeNameEdge)
      .padding(.vertical, ThemeSpacing.worktreeNameVertical)
      .background(ThemeColors.raised, in: shape)
    }
  }

  static func base(
    of naming: WorktreeNaming?, branch: String?, commit: String, in place: String?
  ) -> String {
    guard let naming, let place else {
      return String(localized: "A name needs letters or digits.")
    }
    let short = String(commit.prefix(Self.shortCommitLength))
    let folder = ((place as NSString).appendingPathComponent(naming.name) as NSString)
      .abbreviatingWithTildeInPath
    guard let branch else { return String(localized: "From \(short), in \(folder)") }
    return String(localized: "From \(branch) at \(short), in \(folder)")
  }

  static func behind(hasChanges: Bool, hasSubmodules: Bool) -> String {
    switch (hasChanges, hasSubmodules) {
    case (true, true):
      String(localized: "Uncommitted changes, ignored files and submodules stay behind.")
    case (true, false):
      String(localized: "Uncommitted changes and ignored files such as .env stay behind.")
    case (false, true): String(localized: "Ignored files such as .env and submodules stay behind.")
    case (false, false): String(localized: "Ignored files such as .env stay behind.")
    }
  }

  static func reason(of inspection: FolderInspection?) -> String? {
    switch inspection {
    case .bare: String(localized: "A new worktree is not offered: the repository is bare.")
    case .unborn:
      String(localized: "A new worktree is not offered: the repository has no commit yet.")
    case .midway:
      String(localized: "A new worktree is not offered: a merge, rebase or bisect is under way.")
    case .unreadable(let fault):
      String(localized: "A new worktree is not offered: \(GitSentences.sentence(of: fault))")
    case .offered, .notARepository, nil: nil
    }
  }
}
