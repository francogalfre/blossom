import Bridge
import SwiftUI

struct CommandResultsView: View {
  let model: NotchModel
  let group: Bridge.CommandGroup

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      caption
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textTertiary)
        .padding(.horizontal, ThemeSpacing.listRowEdge)
        .accessibilityAddTraits(.isHeader)
      ForEach(group.results, id: \.command) { result in
        CommandResultView(result: result, accent: model.accent) {
          model.run(result.command)
        }
        .id(result.command)
      }
    }
  }

  private var caption: Text {
    switch group.kind {
    case .waitingForYou: Text("Waiting for you")
    case .sessions: Text("Sessions")
    case .blossom: Text("Blossom")
    }
  }
}
