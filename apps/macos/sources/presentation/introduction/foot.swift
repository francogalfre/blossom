import SwiftUI

struct IntroductionFooterView<Leading: View, Trailing: View>: View {
  @ViewBuilder let leading: Leading
  @ViewBuilder let trailing: Trailing

  var body: some View {
    HStack(spacing: ThemeSpacing.introductionKeycap) {
      leading
      Spacer(minLength: ThemeSpacing.introductionKeycap)
      trailing
    }
    .padding(.top, ThemeSpacing.introductionFooterTop)
    .padding(.horizontal, ThemeSpacing.introductionEdge)
    .padding(.bottom, ThemeSpacing.introductionFooterBottom)
    .overlay(alignment: .top) {
      HairlineView()
    }
  }
}
