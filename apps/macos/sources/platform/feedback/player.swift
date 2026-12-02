import AppKit

@MainActor
public final class FeedbackPlayer {
  public init() {}

  public func play(soundNamed name: String) {
    NSSound(named: name)?.play()
  }

  public func tap() {
    NSHapticFeedbackManager.defaultPerformer.perform(.alignment, performanceTime: .now)
  }
}
