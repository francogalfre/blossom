import SwiftUI

struct SettingsPaneView<Accessory: View, Groups: View>: View {
  let title: LocalizedStringKey
  let sentence: LocalizedStringKey?
  @ViewBuilder let accessory: Accessory
  @ViewBuilder let groups: Groups

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.paneBlock) {
      HStack(alignment: .center, spacing: ThemeSpacing.paneAccessory) {
        VStack(alignment: .leading, spacing: ThemeSpacing.paneSentence) {
          Text(title)
            .font(ThemeTypography.windowTitle)
            .foregroundStyle(ThemeWindowColors.text)
            .accessibilityAddTraits(.isHeader)
          if let sentence {
            Text(sentence)
              .font(ThemeTypography.body)
              .foregroundStyle(ThemeWindowColors.textSecondary)
          }
        }
        Spacer(minLength: 0)
        accessory
      }
      groups
    }
    .padding(.top, ThemeSpacing.paneTop)
    .padding(.horizontal, ThemeSpacing.paneEdge)
    .padding(.bottom, ThemeSpacing.paneBottom)
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }
}

extension SettingsPaneView where Accessory == EmptyView {
  init(title: LocalizedStringKey, @ViewBuilder groups: () -> Groups) {
    self.init(title: title, sentence: nil, accessory: { EmptyView() }, groups: groups)
  }
}
