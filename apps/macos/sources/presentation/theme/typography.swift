import AppKit
import SwiftUI

enum ThemeTypography {
  static let tileInitials = Font.system(size: 9, weight: .semibold)
  static let headerTileInitials = Font.system(size: 12, weight: .semibold)
  static let windowTitle = Font.system(size: 17, weight: .semibold)
  static let title = Font.system(size: 13, weight: .semibold)
  static var query: NSFont { NSFont.systemFont(ofSize: 13, weight: .semibold) }
  static let live = Font.system(size: 13, weight: .medium)
  static let liveMeasure = Font.system(size: 13).monospacedDigit()
  static let body = Font.system(size: 12)
  static let bodySelected = Font.system(size: 12, weight: .medium)
  static let button = Font.system(size: 12, weight: .medium)
  static let label = Font.system(size: 11, weight: .medium).monospacedDigit()
  static let caption = Font.system(size: 11).monospacedDigit()
  static let requestCode = Font(
    CTFontCreateWithFontDescriptor(
      CTFontDescriptorCreateWithAttributes(
        [
          kCTFontFamilyNameAttribute: "Geist Mono",
          kCTFontFeatureSettingsAttribute: [
            [kCTFontOpenTypeFeatureTag: "liga", kCTFontOpenTypeFeatureValue: 0]
          ],
        ] as CFDictionary
      ),
      12,
      nil
    )
  )
}
