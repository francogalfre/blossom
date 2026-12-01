import AppKit
import Testing

@testable import Platform

@MainActor
struct FrontmostTests {
  @Test func thePresentationIsPublishedOnceWhenItIsFirstWatched() async {
    _ = NSApplication.shared
    var hasPublished = false

    for await _ in Frontmost.presentationChanges.values {
      hasPublished = true
      break
    }

    #expect(hasPublished)
  }
}
