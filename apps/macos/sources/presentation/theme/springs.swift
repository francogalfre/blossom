import SwiftUI

struct ShapeSprings: Equatable {
  let widthDuration: TimeInterval
  let widthBounce: Double
  let heightDuration: TimeInterval
  let heightBounce: Double

  var width: Spring {
    Spring(duration: widthDuration, bounce: widthBounce)
  }

  var height: Spring {
    Spring(duration: heightDuration, bounce: heightBounce)
  }
}
