import SwiftUI

enum ThemeMotion {
  static func ear(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(response: 0.35, dampingFraction: 0.8)
  }
}
