import SwiftUI

struct SegmentedPalette {
  static let window = SegmentedPalette(
    track: AnyShapeStyle(ThemeWindowColors.segmentedTrack),
    selection: AnyShapeStyle(ThemeWindowColors.segmentedSelection),
    text: AnyShapeStyle(ThemeWindowColors.text),
    selectedText: AnyShapeStyle(ThemeWindowColors.text)
  )
  static let notch = SegmentedPalette(
    track: AnyShapeStyle(ThemeColors.raised),
    selection: AnyShapeStyle(ThemeColors.primaryFill),
    text: AnyShapeStyle(ThemeColors.textSecondary),
    selectedText: AnyShapeStyle(ThemeColors.onPrimary)
  )

  let track: AnyShapeStyle
  let selection: AnyShapeStyle
  let text: AnyShapeStyle
  let selectedText: AnyShapeStyle
}
