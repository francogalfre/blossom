import SwiftUI

struct LiveExtentKey: PreferenceKey {
  static let defaultValue: CGRect? = nil

  static func reduce(value: inout CGRect?, nextValue: () -> CGRect?) {
    guard let next = nextValue() else { return }
    value = value?.union(next) ?? next
  }
}
