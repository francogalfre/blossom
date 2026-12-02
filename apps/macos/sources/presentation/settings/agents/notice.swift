import SwiftUI

struct AdapterNoticeView: View {
  let sentence: LocalizedStringKey
  var action: LocalizedStringKey?
  var actionLabel: Text?
  var perform: () -> Void = {}

  var body: some View {
    HStack(spacing: ThemeSpacing.adapterRowItem) {
      Text(sentence)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      Spacer(minLength: 0)
      if let action {
        WindowButtonView(title: action, isPrimary: false, action: perform)
          .accessibilityLabel(actionLabel ?? Text(action))
      }
    }
    .modifier(AdapterInset())
  }
}
