import Bridge
import SwiftUI

struct StoppedAdapterView: View {
  let name: String
  let reason: StopReason
  let startAgain: () -> Void

  var body: some View {
    HStack(spacing: ThemeSpacing.adapterRowItem) {
      Text(sentence)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      Spacer(minLength: 0)
      WindowButtonView(title: "Start again", isPrimary: false, action: startAgain)
        .accessibilityLabel("Start \(name) again")
    }
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .padding(.vertical, ThemeSpacing.stoppedVertical)
    .background(
      ThemeWindowColors.controlFill,
      in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
    )
  }

  private var sentence: LocalizedStringKey {
    switch reason {
    case .commandNotFound:
      "Blossom could not find its command in the folders it searches."
    case .packageNotFound:
      "Blossom could not find its package, or found it changed."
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
}
