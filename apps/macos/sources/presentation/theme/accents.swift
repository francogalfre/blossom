import Bridge
import SwiftUI

enum ThemeAccents {
  static func color(of accent: Accent) -> Color {
    switch accent {
    case .bloom: Color(hexadecimal: 0xE0489E)
    case .violet: Color(hexadecimal: 0x7C5CFF)
    case .sky: Color(hexadecimal: 0x3B82F6)
    case .graphite: Color(hexadecimal: 0x8E8E93)
    }
  }
}
