import Bridge
import SwiftUI

enum AdapterSentences {
  static func stopped(_ reason: StopReason) -> LocalizedStringKey {
    switch reason {
    case .commandNotFound:
      "Blossom could not find its command in the folders it searches."
    case .packageNotFound:
      "Blossom could not find this adapter among the ones it brings."
    case .launchFailed:
      "Its command was found and could not be started."
    case .incompatibleVersion:
      "It speaks a version of the protocol that this Blossom does not."
    case .invalidManifest:
      "It introduced itself in a way Blossom could not read."
    case .tooManyAgents:
      "It brought more agents than Blossom keeps for one adapter."
    case .manifestOverdue:
      "It did not introduce itself in time."
    case .exited:
      "It stopped running."
    case .tooManySessions:
      "It started more sessions than Blossom keeps for one agent."
    case .tooManyRequests:
      "It asked more at once than Blossom keeps for one agent."
    case .stoppedReading:
      "It stopped reading what Blossom sends it."
    }
  }

  static func leftAlone(_ fault: HooksFault) -> LocalizedStringKey {
    switch fault {
    case .notJson:
      "Its configuration file is not plain JSON, so Blossom left it as it was."
    case .notUnderstood:
      "Its configuration file has a shape Blossom does not know, so Blossom left it as it was."
    case .tooLarge:
      "Its configuration file is too large for Blossom to change."
    case .hardLinked:
      "Its configuration file has other hard links, so Blossom left it alone."
    case .notAFile:
      "Its configuration file is a folder or a link to nothing, so Blossom left it alone."
    case .notYours:
      "Its configuration file belongs to another user, so Blossom left it alone."
    case .readOnly:
      "Its configuration file is read-only, so Blossom left it as it was."
    case .unreadable:
      "Blossom could not read its configuration file."
    case .changedMeanwhile:
      "Its configuration file changed while Blossom was writing it, so nothing was written."
    case .notWritten:
      "Blossom could not write its configuration file, so it is as it was."
    case .missingTemplate:
      "Blossom could not find the files of this adapter."
    }
  }

  static func repair(_ hooks: Hooks) -> LocalizedStringKey? {
    switch hooks {
    case .absent: "Its hooks are not in place, so its sessions do not reach Blossom."
    case .partial: "Some of its hooks are missing."
    case .outdated: "Its hooks are not the ones this Blossom installs."
    case .unknown, .notNeeded, .complete, .leftAlone: nil
    }
  }

  static func requirement(of adapter: IncludedAdapter) -> LocalizedStringKey? {
    switch adapter {
    case .claude: "Claude Code runs its hooks only in folders you trusted in it."
    case .codex: "Codex runs these hooks once you trust them: open /hooks in Codex."
    case .gemini: "Gemini CLI runs its hooks only in folders you trusted in it."
    case .cursor:
      "If its sessions do not show, your Cursor may read hooks only from a project: put them in its .cursor/hooks.json."
    case .openCode, .actions: nil
    }
  }
}
