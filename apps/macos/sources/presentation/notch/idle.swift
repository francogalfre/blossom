import Bridge
import SwiftUI

struct IdleView: View {
  let tiles: [Tile]

  var body: some View {
    StackView(tiles: tiles)
      .padding(.horizontal, ThemeSpacing.earEdge)
  }
}
