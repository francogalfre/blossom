import Bridge
import SwiftUI

struct SessionNameFieldView: View {
  let model: NotchModel

  static func of(_ row: SessionRow, in model: NotchModel) -> Self? {
    model.shownPeek?.renaming?.sessionIdentifier == row.identifier ? Self(model: model) : nil
  }

  var body: some View {
    LineFieldView(
      text: model.nameDraft,
      placeholder: String(localized: "Leave empty for the automatic name"),
      label: String(localized: "Session name"),
      font: ThemeTypography.name,
      change: { model.typeName($0) },
      selectNext: {},
      selectPrevious: {},
      submit: { model.saveName() },
      close: { model.stepBack() }
    )
  }
}
