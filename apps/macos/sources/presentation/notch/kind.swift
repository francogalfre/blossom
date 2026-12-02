enum SurfaceKind: Equatable {
  case ear
  case peek
  case request
  case command
  case toast

  var arrival: ShapeSprings {
    switch self {
    case .ear: ThemeMotion.earArrival
    case .peek: ThemeMotion.peekArrival
    case .request: ThemeMotion.requestArrival
    case .command: ThemeMotion.commandArrival
    case .toast: ThemeMotion.toastArrival
    }
  }

  var departure: ShapeSprings {
    switch self {
    case .ear: ThemeMotion.earDeparture
    case .peek: ThemeMotion.peekDeparture
    case .request: ThemeMotion.requestDeparture
    case .command: ThemeMotion.commandDeparture
    case .toast: ThemeMotion.toastDeparture
    }
  }
}
