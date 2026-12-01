import AppKit
import Combine

public enum Frontmost {
  @MainActor
  public static var isFullScreen: Bool {
    NSApplication.shared.currentSystemPresentationOptions.contains(.fullScreen)
  }

  @MainActor
  public static var presentationChanges: AnyPublisher<Void, Never> {
    NSApplication.shared.publisher(for: \.currentSystemPresentationOptions)
      .map { @Sendable _ in }
      .eraseToAnyPublisher()
  }
}
