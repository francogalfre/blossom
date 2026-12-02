import Bridge
import SwiftUI

struct AvailableAdapterRowView: View {
  let model: SettingsModel
  let available: AvailableAdapter
  @State private var isChoosingRepositories = false

  var body: some View {
    VStack(spacing: 0) {
      HStack(spacing: ThemeSpacing.adapterRowItem) {
        AdapterTileView(tile: available.tile, isOn: false)
          .accessibilityHidden(true)
        HStack(spacing: ThemeSpacing.adapterRowItem) {
          AdapterNameView(
            name: available.tile.displayName,
            origin: .included(adapter: available.adapter),
            commandLine: "",
            isDimmed: true
          )
          Spacer(minLength: 0)
          if available.isWorking {
            AdapterStateView(label: "Updating")
          } else {
            AdapterStateView(label: "Off", color: ThemeWindowColors.textTertiary)
          }
        }
        .accessibilityElement(children: .combine)
        if hasHooksLeft && !available.isWorking {
          WindowButtonView(title: "Disconnect", isPrimary: false) {
            model.disconnect(available.adapter)
          }
          .accessibilityLabel("Disconnect \(available.tile.displayName)")
        }
        SwitchView(
          label: Text(verbatim: available.tile.displayName),
          isOn: Binding(
            get: { available.isWorking || isChoosingRepositories },
            set: { isOn in turn(isOn) }
          )
        )
      }
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .frame(height: ThemeSizes.adapterRow)
      if isChoosingRepositories {
        RepositoriesView(model: model, listing: model.repositories) {
          isChoosingRepositories = false
        }
      } else if !available.isWorking, case .leftAlone(let fault) = available.connection.hooks {
        AdapterNoticeView(
          sentence: AdapterSentences.leftAlone(fault),
          action: "Try again",
          actionLabel: Text("Connect \(available.tile.displayName) again")
        ) {
          model.connect(available.adapter)
        }
      }
    }
  }

  private var hasHooksLeft: Bool {
    switch available.connection.hooks {
    case .complete, .partial, .outdated: true
    case .unknown, .notNeeded, .absent, .leftAlone: false
    }
  }

  private func turn(_ isOn: Bool) {
    guard isOn else {
      isChoosingRepositories = false
      return
    }
    if available.adapter == .actions {
      isChoosingRepositories = true
      model.listRepositories()
    } else {
      model.connect(available.adapter)
    }
  }
}
