import Bridge
import Foundation
import SwiftUI

struct NewSessionPlacesView: View {
  let model: NotchModel
  let form: ShownNewSession
  @State private var listHeight: CGFloat = 0

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
      HStack(spacing: ThemeSpacing.rowItem) {
        Text("Project")
          .font(ThemeTypography.label)
          .foregroundStyle(ThemeColors.textSecondary)
          .accessibilityHidden(true)
        Spacer(minLength: ThemeSpacing.rowItem)
        if case .offered = form.inspection {
          SegmentedView(
            label: "Works in",
            options: [(.folder, "The folder"), (.newWorktree, "A new worktree")],
            selection: Binding(
              get: { form.workPlace },
              set: { model.choose($0) }
            ),
            palette: .notch
          )
        }
      }
      ScrollView {
        VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
          ForEach(form.folders, id: \.path) { folder in
            row(for: folder)
          }
          choosing
          if !form.made.isEmpty || form.removed != nil {
            MadeWorktreesView(model: model, made: form.made, removed: form.removed)
          }
        }
        .onGeometryChange(for: CGFloat.self) { geometry in
          geometry.size.height
        } action: { height in
          listHeight = height
        }
      }
      .scrollBounceBehavior(.basedOnSize)
      .frame(
        minHeight: min(listHeight, ThemeSizes.newSessionFoldersLeast),
        maxHeight: min(listHeight, ThemeSizes.newSessionFoldersLimit)
      )
      .accessibilityLabel(Text("Project"))
    }
  }

  private var choosing: some View {
    Button {
      model.chooseAnotherFolder()
    } label: {
      Text("Choose a folder…")
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, ThemeSpacing.folderRowVertical)
        .padding(.horizontal, ThemeSpacing.listRowEdge)
        .contentShape(Rectangle())
    }
    .buttonStyle(.pressing)
  }

  private func row(for folder: OfferedFolder) -> some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.row, style: .continuous)

    return HStack(spacing: ThemeSpacing.rowItem) {
      Button {
        model.choose(folder)
      } label: {
        HStack(spacing: ThemeSpacing.rowItem) {
          VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
            Text(verbatim: folder.name)
              .font(ThemeTypography.rowTitle)
              .foregroundStyle(ThemeColors.text)
            Text(verbatim: Self.detail(of: folder))
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.textSecondary)
              .truncationMode(.middle)
          }
          .lineLimit(1)
          .frame(maxWidth: .infinity, alignment: .leading)
          if folder.isChosen {
            Image(systemName: ThemeSymbols.check)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.text)
              .accessibilityHidden(true)
          }
        }
        .padding(.vertical, ThemeSpacing.folderRowVertical)
        .padding(.leading, ThemeSpacing.listRowEdge)
        .contentShape(Rectangle())
      }
      .buttonStyle(.pressing)
      .accessibilityAddTraits(folder.isChosen ? .isSelected : [])
      if folder.isRemembered {
        Button {
          model.forget(folder)
        } label: {
          Image(systemName: ThemeSymbols.forgetFolder)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textTertiary)
            .frame(width: ThemeSizes.control, height: ThemeSizes.control)
            .contentShape(Rectangle())
        }
        .buttonStyle(.pressing)
        .help(Text("Forget this folder"))
        .accessibilityLabel(Text("Forget \(folder.name)"))
      }
    }
    .padding(.trailing, folder.isRemembered ? 0 : ThemeSpacing.listRowEdge)
    .background {
      if folder.isChosen {
        shape.fill(ThemeColors.raised)
      }
    }
  }

  static func detail(of folder: OfferedFolder) -> String {
    let place = (folder.path as NSString).abbreviatingWithTildeInPath
    guard folder.sessionCount > 0 else { return place }
    return place + " · " + String(localized: "\(Int(folder.sessionCount)) sessions now")
  }
}
