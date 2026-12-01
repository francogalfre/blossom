import Bridge
import SwiftUI

struct ToastMessageView: View {
  let model: NotchModel
  let toast: Toast

  var body: some View {
    VStack(spacing: ThemeSpacing.toastLine) {
      title
        .font(ThemeTypography.title)
        .foregroundStyle(ThemeColors.text)
      line
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
    }
    .lineLimit(1)
    .frame(maxWidth: .infinity)
    .padding(.top, ThemeSpacing.toastTop)
    .padding(.horizontal, ThemeSpacing.panelEdge)
    .padding(.bottom, ThemeSpacing.toastBottom)
    .accessibilityElement(children: .combine)
    .task(id: toast.identifier) {
      try? await Task.sleep(for: .seconds(ThemeMotion.toastHold))
      guard !Task.isCancelled else { return }
      model.toastHeld(toast)
    }
  }

  private var title: Text {
    switch toast.badge {
    case .needsYou: Text("\(toast.agent.displayName) needs you")
    case .failed: Text("\(toast.agent.displayName) failed")
    case .done: Text("\(toast.agent.displayName) is done")
    }
  }

  private var line: Text {
    if let stage = toast.stage {
      return Text("Stopped at \(stage)")
    }
    if let line = toast.line {
      return Text(verbatim: line)
    }
    return switch toast.badge {
    case .needsYou: Text("It is waiting for you")
    case .failed: Text("It stopped on an error")
    case .done: toast.isRun ? Text("The run finished") : Text("It is your turn")
    }
  }
}
