import SwiftUI

enum ThemeWindowColors {
  static let window = AdaptiveColor(
    dark: Color(hexadecimal: 0x131315),
    light: Color(hexadecimal: 0xFBFBFA)
  )
  static let sidebar = AdaptiveColor(
    dark: Color(hexadecimal: 0x0C0C0E),
    light: Color(hexadecimal: 0xF1F1F0)
  )
  static let container = AdaptiveColor(
    dark: Color.clear,
    light: Color.white
  )
  static let text = AdaptiveColor(
    dark: Color(hexadecimal: 0xF5F5F7),
    light: Color(hexadecimal: 0x1B1B1D)
  )
  static let textSecondary = AdaptiveColor(
    dark: Color(hexadecimal: 0xA1A1A6),
    light: Color(hexadecimal: 0x63636A)
  )
  static let textTertiary = ContrastColor(
    standard: AdaptiveColor(
      dark: Color(hexadecimal: 0x7D7D85),
      light: Color(hexadecimal: 0x6F6F76)
    ),
    increased: AdaptiveColor(
      dark: Color(hexadecimal: 0x909097),
      light: Color(hexadecimal: 0x68686F)
    )
  )
  static let border = ContrastColor(
    standard: AdaptiveColor(
      dark: Color.white.opacity(0.10),
      light: Color.black.opacity(0.10)
    ),
    increased: AdaptiveColor(
      dark: Color.white.opacity(0.40),
      light: Color.black.opacity(0.46)
    )
  )
  static let rowSeparator = ContrastColor(
    standard: AdaptiveColor(
      dark: Color.white.opacity(0.08),
      light: Color.black.opacity(0.07)
    ),
    increased: AdaptiveColor(
      dark: Color.white.opacity(0.40),
      light: Color.black.opacity(0.46)
    )
  )
  static let selectedItem = AdaptiveColor(
    dark: Color.white.opacity(0.08),
    light: Color.black.opacity(0.07)
  )
  static let switchOff = AdaptiveColor(
    dark: Color.white.opacity(0.16),
    light: Color.black.opacity(0.16)
  )
  static let switchKnobOn = Color.white
  static let switchKnobOff = AdaptiveColor(
    dark: Color(hexadecimal: 0xA1A1A6),
    light: Color.white
  )
  static let segmentedTrack = AdaptiveColor(
    dark: Color.white.opacity(0.08),
    light: Color.black.opacity(0.07)
  )
  static let segmentedSelection = AdaptiveColor(
    dark: Color.white.opacity(0.16),
    light: Color.white
  )
  static let keycapBorder = ContrastColor(
    standard: AdaptiveColor(
      dark: Color.white.opacity(0.18),
      light: Color.black.opacity(0.18)
    ),
    increased: AdaptiveColor(
      dark: Color.white.opacity(0.40),
      light: Color.black.opacity(0.46)
    )
  )
  static let controlFill = AdaptiveColor(
    dark: Color.white.opacity(0.08),
    light: Color.black.opacity(0.07)
  )
  static let primaryFill = text
  static let onPrimary = window
}
