import SwiftUI

struct ReplySteeringView: View {
  let canInterrupt: Bool
  let isStopAsked: Bool
  let stop: () -> Void
  let interrupt: () -> Void
  let queue: () -> Void

  var body: some View {
    HStack(spacing: ThemeSpacing.answer) {
      if canInterrupt {
        button(
          isStopAsked ? "Press again to stop" : "Stop",
          symbol: ThemeSymbols.stop,
          color: ThemeColors.failed,
          fill: Color.clear,
          border: AnyShapeStyle(ThemeColors.failedChipBorder),
          action: stop
        )
        .accessibilityHint(Text("Stops the turn after a second press"))
      }
      Spacer(minLength: 0)
      if canInterrupt {
        button(
          "Interrupt",
          symbol: ThemeSymbols.interrupt,
          color: ThemeColors.text,
          fill: ThemeColors.raised,
          border: AnyShapeStyle(ThemeColors.hairline),
          action: interrupt
        )
        .accessibilityHint(Text("Stops the turn and sends what you typed"))
      }
      button(
        "Queue",
        symbol: ThemeSymbols.queue,
        color: ThemeColors.onPrimary,
        fill: ThemeColors.primaryFill,
        border: AnyShapeStyle(ThemeColors.primaryFill),
        action: queue
      )
      .accessibilityHint(Text("Sends what you typed when the turn ends"))
    }
  }

  private func button(
    _ title: LocalizedStringKey,
    symbol: String,
    color: Color,
    fill: Color,
    border: AnyShapeStyle,
    action: @escaping () -> Void
  ) -> some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    return Button(action: action) {
      HStack(spacing: ThemeSpacing.controlItem) {
        Image(systemName: symbol)
          .font(ThemeTypography.caption)
          .accessibilityHidden(true)
        Text(title)
          .font(ThemeTypography.button)
          .lineLimit(1)
      }
      .foregroundStyle(color)
      .padding(.horizontal, ThemeSpacing.steeringHorizontal)
      .frame(height: ThemeSizes.control)
      .background(fill, in: shape)
      .overlay(shape.strokeBorder(border, lineWidth: ThemeSizes.hairline))
      .contentShape(shape)
    }
    .buttonStyle(.pressing)
  }
}
