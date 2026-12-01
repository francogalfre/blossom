import CoreGraphics

struct DescriptionReading: Equatable {
  private var identifier: String?
  private var isMeasured = false
  private var isOverflowing = false
  private var hasReachedTheEnd = false

  mutating func measure(
    _ identifier: String,
    contentHeight: CGFloat,
    visibleHeight: CGFloat,
    contentBottom: CGFloat
  ) {
    if identifier != self.identifier {
      self = DescriptionReading()
      self.identifier = identifier
    }
    isMeasured = true
    isOverflowing = contentHeight > visibleHeight + ThemeSizes.readingTolerance
    if isOverflowing && contentBottom <= visibleHeight + ThemeSizes.readingTolerance {
      hasReachedTheEnd = true
    }
  }

  func letsKeysApprove(_ identifier: String) -> Bool {
    identifier == self.identifier && isMeasured && (!isOverflowing || hasReachedTheEnd)
  }

  func asksToScroll(_ identifier: String) -> Bool {
    identifier == self.identifier && isOverflowing && !hasReachedTheEnd
  }
}
