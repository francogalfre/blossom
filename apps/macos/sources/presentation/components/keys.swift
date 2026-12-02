import SwiftUI

struct KeysView: View {
  let keys: [String]

  var body: some View {
    HStack(spacing: ThemeSpacing.keycapItem) {
      ForEach(keys, id: \.self) { key in
        KeycapView(key: LocalizedStringKey(key), isOnPrimary: false)
      }
    }
  }
}

extension KeysView {
  static let settings = KeysView(keys: ["⌘", ","])
}
