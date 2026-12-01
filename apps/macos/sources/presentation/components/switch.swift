import SwiftUI

struct SwitchView: View {
  let label: Text
  @Binding var isOn: Bool

  var body: some View {
    Button {
      isOn.toggle()
    } label: {
      Capsule()
        .fill(isOn ? AnyShapeStyle(.tint) : AnyShapeStyle(ThemeWindowColors.switchOff))
        .frame(width: ThemeSizes.switchTrack.width, height: ThemeSizes.switchTrack.height)
        .overlay(alignment: isOn ? .trailing : .leading) {
          Circle()
            .fill(
              isOn
                ? AnyShapeStyle(ThemeWindowColors.switchKnobOn)
                : AnyShapeStyle(ThemeWindowColors.switchKnobOff)
            )
            .frame(width: ThemeSizes.switchKnob, height: ThemeSizes.switchKnob)
            .padding((ThemeSizes.switchTrack.height - ThemeSizes.switchKnob) / 2)
        }
        .modifier(FocusRing(outline: Capsule()))
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
    .accessibilityRepresentation {
      Toggle(isOn: $isOn) {
        label
      }
      .toggleStyle(.switch)
    }
  }
}
