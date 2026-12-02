import AppKit
import SwiftUI

enum ThemeTypography {
  static let tileInitials = Font.system(size: 9, weight: .semibold)
  static let headerTileInitials = Font.system(size: 12, weight: .semibold)
  static let settingsTileInitials = Font.system(size: 11, weight: .semibold)
  static let windowTitle = Font.system(size: 17, weight: .semibold)
  static let title = Font.system(size: 13, weight: .semibold)
  static let welcomeTitle = Font.system(size: 15, weight: .semibold)
  static var query: NSFont { NSFont.systemFont(ofSize: 13, weight: .semibold) }
  static var name: NSFont { NSFont.systemFont(ofSize: 12) }
  static var captionMeasure: NSFont {
    NSFont.monospacedDigitSystemFont(ofSize: 11, weight: .regular)
  }
  static let live = Font.system(size: 13, weight: .medium)
  static let liveMeasure = Font.system(size: 13).monospacedDigit()
  static let body = Font.system(size: 12)
  static let bodySelected = Font.system(size: 12, weight: .medium)
  static let button = Font.system(size: 12, weight: .medium)
  static let rowTitle = Font.system(size: 12, weight: .medium)
  static let projectName = Font.system(size: 12, weight: .semibold)
  static let label = Font.system(size: 11, weight: .medium).monospacedDigit()
  static let caption = Font.system(size: 11).monospacedDigit()
  static let code = geistMono(size: 11)
  static let largeKeycap = Font.system(size: 13)
  static let checkboxMark = Font.system(size: 9, weight: .bold)
  static let addSymbol = Font.system(size: 10, weight: .bold)
  static let requestCode = geistMono(size: 12)
  static let planHeading = Font.system(size: 13, weight: .semibold)
  static let planSubheading = Font.system(size: 12, weight: .semibold)
  static let planStrong = Font.system(size: 12, weight: .semibold)
  static let planEmphasis = Font.system(size: 12).italic()
  static let planStrongEmphasis = Font.system(size: 12, weight: .semibold).italic()
  static var typing: NSFont { NSFont.systemFont(ofSize: 12) }

  private static func geistMono(size: CGFloat) -> Font {
    Font(
      CTFontCreateWithFontDescriptor(
        CTFontDescriptorCreateWithAttributes(
          [
            kCTFontFamilyNameAttribute: "Geist Mono",
            kCTFontFeatureSettingsAttribute: [
              [kCTFontOpenTypeFeatureTag: "liga", kCTFontOpenTypeFeatureValue: 0]
            ],
          ] as CFDictionary
        ),
        size,
        nil
      )
    )
  }
}
