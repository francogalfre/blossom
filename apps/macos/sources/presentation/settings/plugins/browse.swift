import Bridge
import SwiftUI

struct PluginCatalogView: View {
  let model: SettingsModel

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.groupCaption) {
      HStack(alignment: .center, spacing: ThemeSpacing.paneAccessory) {
        VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
          Text("Catalog")
            .font(ThemeTypography.rowTitle)
            .foregroundStyle(ThemeWindowColors.text)
            .accessibilityAddTraits(.isHeader)
          Text(
            "Plugins of Blossom's repository, reviewed and signed by its maintainer. Blossom asks for the list only when you press the button, and sends nothing about you."
          )
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
        }
        Spacer(minLength: 0)
        browse
      }
      if let failure = catalog?.failure {
        CatalogFaultView(failure: failure)
      }
      switch catalog?.status {
      case .reading:
        Text("Reading the catalog…")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textSecondary)
      case .listed:
        list
      case .closed, nil:
        EmptyView()
      }
    }
  }

  @ViewBuilder private var browse: some View {
    switch catalog?.status {
    case .reading:
      Text("Reading…")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize()
    case .listed:
      WindowButtonView(title: "Refresh", isPrimary: false) {
        model.browseCatalog()
      }
      .accessibilityLabel("Refresh the catalog")
    case .closed, nil:
      WindowButtonView(title: "Browse the catalog", isPrimary: false) {
        model.browseCatalog()
      }
    }
  }

  private var list: some View {
    VStack(spacing: 0) {
      ForEach(entries, id: \.identifier) { entry in
        if entry.identifier != entries.first?.identifier {
          RowSeparatorView()
        }
        CatalogEntryView(
          model: model,
          entry: entry,
          isAdding: catalog?.adding == entry.identifier,
          isBusy: catalog?.adding != nil
        )
      }
      if entries.isEmpty {
        Text("The catalog lists no plugins yet.")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .frame(maxWidth: .infinity, alignment: .leading)
          .padding(.horizontal, ThemeSpacing.rowEdge)
          .frame(height: ThemeSizes.pluginRow)
      }
    }
    .modifier(SettingsContainer())
  }

  private var catalog: PluginCatalog? {
    model.catalog
  }

  private var entries: [CatalogPlugin] {
    catalog?.entries ?? []
  }
}
