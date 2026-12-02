import SwiftUI

enum ThemeColors {
  static let notch = Color.black
  static let text = Color(hexadecimal: 0xF5F5F7)
  static let textSecondary = Color(hexadecimal: 0xA1A1A6)
  static let textTertiary = Color(hexadecimal: 0x7D7D85)
  static let raised = Color.white.opacity(0.07)
  static let hairline = Color.white.opacity(0.10)
  static let escapedFill = Color.white.opacity(0.16)
  static let primaryFill = Color(hexadecimal: 0xF5F5F7)
  static let onPrimary = Color(hexadecimal: 0x0E0E10)
  static let keycapBorder = Color.white.opacity(0.18)
  static let keycapBorderOnPrimary = Color.black.opacity(0.22)
  static let largeKeycapBorder = Color.white.opacity(0.28)
  static let checkboxBorder = Color.white.opacity(0.28)
  static let onAccent = Color.white
  static let needsYou = Color(hexadecimal: 0xF5B544)
  static let needsYouChipBorder = needsYou.opacity(0.5)
  static let failed = Color(hexadecimal: 0xF0685C)
  static let failedChipBorder = failed.opacity(0.5)
  static let done = Color(hexadecimal: 0x46C28A)
  static let doneChipBorder = done.opacity(0.5)
  static let statusTrack = Color.white.opacity(0.18)
  static let ringTrack = Color.white.opacity(0.14)
  static let stageFinished = text
  static let stageWorking = text.opacity(0.5)
  static let stageWaiting = Color.white.opacity(0.16)
  static let pluginTile = Color(hexadecimal: 0x636366)
  static let onPluginTile = Color(hexadecimal: 0xF5F5F7)
}

extension Color {
  init(hexadecimal value: UInt32) {
    self.init(
      red: Double(value >> 16 & 0xFF) / 255,
      green: Double(value >> 8 & 0xFF) / 255,
      blue: Double(value & 0xFF) / 255
    )
  }
}
