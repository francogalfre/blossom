import SwiftUI

struct AddingAdapterView: View {
  @Bindable var model: SettingsModel
  @FocusState private var isTyping: Bool

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    HStack(spacing: ThemeSpacing.rowControlItem) {
      TextField(
        text: $model.adapterCommandLine,
        prompt: Text("Command, such as bun run adapter.ts")
          .foregroundStyle(ThemeWindowColors.textTertiary)
      ) {
        Text("Command of the adapter")
      }
      .labelsHidden()
      .textFieldStyle(.plain)
      .font(ThemeTypography.code)
      .foregroundStyle(ThemeWindowColors.text)
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(height: ThemeSizes.control)
      .background(ThemeWindowColors.controlFill, in: shape)
      .overlay {
        if isTyping {
          shape.strokeBorder(.tint, lineWidth: ThemeSizes.focusRing)
        } else {
          shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        }
      }
      .focused($isTyping)
      .onSubmit {
        model.addAdapter()
      }
      WindowButtonView(title: "Cancel", isPrimary: false) {
        model.cancelAddingAdapter()
      }
      WindowButtonView(title: "Add", isPrimary: false) {
        model.addAdapter()
      }
    }
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .frame(height: ThemeSizes.adapterRow)
    .onExitCommand {
      model.cancelAddingAdapter()
    }
    .onAppear {
      isTyping = true
    }
  }
}
