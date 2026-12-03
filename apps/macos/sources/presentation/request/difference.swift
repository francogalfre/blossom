import Bridge
import SwiftUI

struct RequestChangesView: View {
  enum Row {
    case file(Int)
    case line(Int, Int)
  }

  let changes: [FileChange]
  let scrollsWithKeys: Bool
  @State private var foldedFiles: Set<Int> = []

  var body: some View {
    let rows = rows

    ContentScrollView(
      rowCount: rows.count,
      label: String(localized: "What the request would change"),
      scrollsWithKeys: scrollsWithKeys
    ) { index in
      switch rows[index] {
      case .file(let file):
        ChangedFileView(change: changes[file], isFolded: foldedFiles.contains(file)) {
          if foldedFiles.contains(file) {
            foldedFiles.remove(file)
          } else {
            foldedFiles.insert(file)
          }
        }
        .overlay(alignment: .top) {
          if file > 0 {
            HairlineView()
          }
        }
      case .line(let file, let line):
        ChangedLineView(line: changes[file].lines[line])
      }
    }
  }

  private var rows: [Row] {
    changes.indices.flatMap { file in
      let lines =
        foldedFiles.contains(file) ? [] : changes[file].lines.indices.map { Row.line(file, $0) }
      return [Row.file(file)] + lines
    }
  }
}
