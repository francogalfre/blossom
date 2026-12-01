import SwiftUI

extension View {
  func crossFading(
    at place: some Hashable,
    with transition: AnyTransition,
    reduceMotion: Bool
  ) -> some View {
    id(reduceMotion ? place : nil)
      .transition(transition)
  }
}
