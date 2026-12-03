import Bridge
import Foundation

enum GitSentences {
  static func sentence(of fault: GitFault) -> String {
    switch fault {
    case .missing: String(localized: "git was not found.")
    case .slow: String(localized: "git took too long.")
    case .failed(let said): String(localized: "git said: \(said)")
    }
  }

  static func sentence(of failure: WorktreeFailure) -> String {
    switch failure {
    case .unoffered:
      String(localized: "Not started: a new worktree is not offered for this folder.")
    case .unnamed: String(localized: "Not started: the name needs letters or digits.")
    case .branchTaken(let branch):
      String(localized: "Not started: the branch \(branch) already exists. Choose another name.")
    case .folderTaken(let folder):
      String(
        localized:
          "Not started: \((folder as NSString).abbreviatingWithTildeInPath) already exists. Choose another name."
      )
    case .git(let fault): String(localized: "Not started: \(sentence(of: fault))")
    }
  }
}
