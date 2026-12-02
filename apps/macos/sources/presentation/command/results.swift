import Bridge
import SwiftUI

struct CommandResultsView: View {
  let model: NotchModel
  let group: Bridge.CommandGroup

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      caption
        .lineLimit(1)
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textTertiary)
        .padding(.horizontal, ThemeSpacing.listRowEdge)
        .accessibilityAddTraits(.isHeader)
      ForEach(group.results, id: \.command) { result in
        CommandResultView(result: result, pluginTile: pluginTile, accent: model.accent) {
          model.run(result.command)
        }
        .padding(.leading, result.isInProject ? ThemeSpacing.projectIndent : .zero)
        .id(result.command)
      }
    }
  }

  private var pluginTile: PluginTile? {
    guard case .plugin(let tile) = group.kind else { return nil }
    return tile
  }

  private var caption: Text {
    switch group.kind {
    case .waitingForYou: Text("Waiting for you")
    case .plugin(let tile): Text(verbatim: tile.displayName)
    case .sessions: Text("Sessions")
    case .blossom: Text("Blossom")
    }
  }
}
