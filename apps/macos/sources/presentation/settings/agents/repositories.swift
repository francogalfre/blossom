import Bridge
import SwiftUI

struct RepositoriesView: View {
  let model: SettingsModel
  let listing: RepositoryListing
  let close: () -> Void
  @State private var chosen: Set<String> = []

  var body: some View {
    switch listing {
    case .closed, .reading:
      AdapterNoticeView(sentence: "Asking gh for your repositories.")
    case .failed(let fault):
      AdapterNoticeView(
        sentence: fault == .signedOut
          ? "gh is not signed in to GitHub. Run gh auth login in a terminal, then try again."
          : "gh could not list your repositories.",
        action: "Try again"
      ) {
        model.listRepositories()
      }
    case .listed(let repositories):
      VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
        Text("Choose the repositories whose runs Blossom shows.")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textSecondary)
        ScrollView {
          VStack(alignment: .leading, spacing: ThemeSpacing.repositoryRow) {
            ForEach(repositories, id: \.self) { repository in
              Toggle(
                isOn: Binding(
                  get: { chosen.contains(repository) },
                  set: { isOn in
                    if isOn {
                      chosen.insert(repository)
                    } else {
                      chosen.remove(repository)
                    }
                  }
                )
              ) {
                Text(verbatim: repository)
                  .font(ThemeTypography.code)
                  .foregroundStyle(ThemeWindowColors.text)
              }
              .toggleStyle(.checkbox)
            }
          }
          .frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(maxHeight: ThemeSizes.repositoriesLimit)
        HStack(spacing: ThemeSpacing.rowControlItem) {
          Spacer(minLength: 0)
          WindowButtonView(title: "Cancel", isPrimary: false, action: close)
          WindowButtonView(title: "Watch", isPrimary: false) {
            model.watch(repositories.filter(chosen.contains))
            close()
          }
          .disabled(chosen.isEmpty)
          .opacity(chosen.isEmpty ? ThemeOpacity.disabled : ThemeOpacity.shown)
        }
      }
      .modifier(AdapterInset())
    }
  }
}
