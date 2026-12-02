import Foundation

enum PointerPace {
  case prompt
  case patient

  var restDelay: TimeInterval {
    switch self {
    case .prompt: 0.15
    case .patient: 0.25
    }
  }

  var leaveDelay: TimeInterval {
    switch self {
    case .prompt: 0.3
    case .patient: 0.18
    }
  }
}
