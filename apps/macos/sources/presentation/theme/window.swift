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
  static let text = AdaptiveColor(
    dark: Color(hexadecimal: 0xF5F5F7),
    light: Color(hexadecimal: 0x1B1B1D)
  )
  static let textTertiary = AdaptiveColor(
    dark: Color(hexadecimal: 0x7D7D85),
    light: Color(hexadecimal: 0x6F6F76)
  )
  static let border = AdaptiveColor(
    dark: Color.white.opacity(0.10),
    light: Color.black.opacity(0.10)
  )
  static let selectedItem = AdaptiveColor(
    dark: Color.white.opacity(0.08),
    light: Color.black.opacity(0.07)
  )
}
