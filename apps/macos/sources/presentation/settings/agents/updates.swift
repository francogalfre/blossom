import Bridge
import SwiftUI

struct AdapterCatalogView: View {
  let model: SettingsModel

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.groupCaption) {
      HStack(alignment: .center, spacing: ThemeSpacing.paneAccessory) {
        VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
          Text("From the catalog")
            .font(ThemeTypography.rowTitle)
            .foregroundStyle(ThemeWindowColors.text)
            .accessibilityAddTraits(.isHeader)
          Text(
            "Updates of the adapters Blossom has, and adapters of others, reviewed and signed by Blossom's maintainer. Blossom asks for the list only when you press the button, and never updates by itself."
          )
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
        }
        Spacer(minLength: 0)
        check
      }
      if let failure = model.catalog?.failure {
        CatalogFaultView(failure: failure)
      }
      if let failure = adapters?.failure {
        AdapterTroubleView(failure: failure)
      }
      if model.catalog?.status == .reading {
        Text("Reading the catalog…")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textSecondary)
      }
      if !shown.isEmpty || !available.isEmpty || isListed {
        list
      }
    }
  }

  @ViewBuilder private var check: some View {
    switch model.catalog?.status {
    case .reading:
      Text("Reading…")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize()
    case .listed:
      WindowButtonView(title: "Refresh", isPrimary: false) {
        model.browseCatalog()
      }
      .accessibilityLabel("Check the catalog again")
    case .closed, nil:
      WindowButtonView(title: "Check the catalog", isPrimary: false) {
        model.browseCatalog()
      }
    }
  }

  private var list: some View {
    VStack(spacing: 0) {
      ForEach(shown, id: \.identifier) { adapter in
        if adapter.identifier != shown.first?.identifier {
          RowSeparatorView()
        }
        InstalledAdapterView(
          model: model,
          adapter: adapter,
          isInstalling: adapters?.installing == adapter.identifier,
          isBusy: isBusy
        )
      }
      ForEach(available, id: \.identifier) { adapter in
        if !shown.isEmpty || adapter.identifier != available.first?.identifier {
          RowSeparatorView()
        }
        OfferedAdapterView(
          model: model,
          adapter: adapter,
          isInstalling: adapters?.installing == adapter.identifier,
          isBusy: isBusy
        )
      }
      if shown.isEmpty && available.isEmpty {
        Text("The catalog has no update and no other adapter for now.")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .frame(maxWidth: .infinity, alignment: .leading)
          .padding(.horizontal, ThemeSpacing.rowEdge)
          .frame(height: ThemeSizes.pluginRow)
      }
    }
    .modifier(SettingsContainer())
  }

  private var adapters: AdapterCatalog? {
    model.adapterCatalog
  }

  private var isListed: Bool {
    model.catalog?.status == .listed
  }

  private var isBusy: Bool {
    adapters?.installing != nil || model.catalog?.adding != nil
  }

  private var shown: [InstalledAdapter] {
    (adapters?.installed ?? []).filter { adapter in
      adapter.update != nil || adapter.trying != nil || adapter.withdrawn != nil
        || adapter.hasChangedHooks
    }
  }

  private var available: [OfferedAdapter] {
    adapters?.available ?? []
  }
}
