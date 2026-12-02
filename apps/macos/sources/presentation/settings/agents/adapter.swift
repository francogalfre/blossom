import Bridge
import SwiftUI

struct AdapterRowView: View {
  let model: SettingsModel
  let adapter: Adapter

  var body: some View {
    VStack(spacing: 0) {
      HStack(spacing: ThemeSpacing.adapterRowItem) {
        AdapterTileView(tile: adapter.tile, isOn: adapter.isOn)
          .accessibilityHidden(true)
        HStack(spacing: ThemeSpacing.adapterRowItem) {
          AdapterNameView(
            name: adapter.name, origin: adapter.origin, commandLine: adapter.commandLine)
          Spacer(minLength: 0)
          if adapter.isWorking {
            AdapterStateView(label: "Updating")
          } else {
            AdapterActivityView(activity: adapter.activity)
          }
        }
        .accessibilityElement(children: .combine)
        if adapter.canBeRemoved {
          WindowButtonView(title: "Remove", isPrimary: false) {
            model.removeAdapter(adapter)
          }
          .accessibilityLabel("Remove \(adapter.name)")
          .accessibilityHint(Text(verbatim: adapter.commandLine))
        }
        if adapter.canBeDisconnected, let included {
          WindowButtonView(title: "Disconnect", isPrimary: false) {
            model.disconnect(included)
          }
          .accessibilityLabel("Disconnect \(adapter.name)")
        }
        SwitchView(
          label: Text(verbatim: adapter.name),
          isOn: Binding(
            get: { adapter.isOn },
            set: { model.switchAdapter(adapter, isOn: $0) }
          )
        )
      }
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .frame(height: ThemeSizes.adapterRow)
      notice
    }
  }

  private var included: IncludedAdapter? {
    guard case .included(let included) = adapter.origin else { return nil }
    return included
  }

  @ViewBuilder private var notice: some View {
    if case .stopped(let reason) = adapter.activity {
      AdapterNoticeView(
        sentence: AdapterSentences.stopped(reason),
        action: "Start again",
        actionLabel: Text("Start \(adapter.name) again")
      ) {
        model.restartAdapter(adapter)
      }
    } else if adapter.isOn, !adapter.isWorking, let included, let connection = adapter.connection {
      if case .leftAlone(let fault) = connection.hooks {
        AdapterNoticeView(
          sentence: AdapterSentences.leftAlone(fault),
          action: "Try again",
          actionLabel: Text("Connect \(adapter.name) again")
        ) {
          model.connect(included)
        }
      } else if let repair = AdapterSentences.repair(connection.hooks) {
        AdapterNoticeView(
          sentence: repair,
          action: "Repair",
          actionLabel: Text("Repair \(adapter.name)")
        ) {
          model.connect(included)
        }
      } else if adapter.activity == .idle,
        let requirement = AdapterSentences.requirement(of: included)
      {
        AdapterNoticeView(sentence: requirement)
      }
    }
  }
}
