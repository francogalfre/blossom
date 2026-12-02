import Bridge
import SwiftUI

struct ToastMessageView: View {
  let model: NotchModel
  let toast: Toast

  var body: some View {
    VStack(spacing: ThemeSpacing.toastLine) {
      Text(verbatim: Self.title(of: toast))
        .font(ThemeTypography.title)
        .foregroundStyle(ThemeColors.text)
      Text(verbatim: Self.line(of: toast))
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
    }
    .lineLimit(1)
    .frame(maxWidth: .infinity)
    .padding(.top, ThemeSpacing.toastTop)
    .padding(.horizontal, ThemeSpacing.panelEdge)
    .padding(.bottom, ThemeSpacing.toastBottom)
    .accessibilityElement(children: .combine)
    .onChange(of: toast.identifier, initial: true) {
      SpokenAnnouncement.post(Self.title(of: toast), Self.line(of: toast))
    }
    .task(id: toast.isHeld ? nil : toast.identifier) {
      guard !toast.isHeld else { return }
      try? await Task.sleep(for: .milliseconds(toast.holdMilliseconds))
      guard !Task.isCancelled else { return }
      model.toastHeld(toast)
    }
  }

  static func title(of toast: Toast) -> String {
    switch toast.badge {
    case .needsYou: String(localized: "\(toast.agent.displayName) needs you")
    case .failed: String(localized: "\(toast.agent.displayName) failed")
    case .done: String(localized: "\(toast.agent.displayName) is done")
    }
  }

  static func line(of toast: Toast) -> String {
    if let stage = toast.stage {
      return String(localized: "Stopped at \(stage)")
    }
    if let line = toast.line {
      return line
    }
    return switch toast.badge {
    case .needsYou: String(localized: "It is waiting for you")
    case .failed: String(localized: "It stopped on an error")
    case .done:
      toast.isRun ? String(localized: "The run finished") : String(localized: "It is your turn")
    }
  }
}
