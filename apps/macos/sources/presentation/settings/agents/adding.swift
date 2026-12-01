import SwiftUI

struct AddingAgentView: View {
  @Bindable var model: SettingsModel
  @FocusState private var isTyping: Bool

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    HStack(spacing: ThemeSpacing.rowControlItem) {
      TextField("Command, such as bun run adapter.ts", text: $model.agentCommandLine)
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
          model.addAgent()
        }
        .accessibilityLabel("Command of the agent")
      WindowButtonView(title: "Cancel", isPrimary: false) {
        model.cancelAddingAgent()
      }
      WindowButtonView(title: "Add", isPrimary: false) {
        model.addAgent()
      }
    }
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .frame(height: ThemeSizes.agentRow)
    .onExitCommand {
      model.cancelAddingAgent()
    }
    .onAppear {
      isTyping = true
    }
  }
}
