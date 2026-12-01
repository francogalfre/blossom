import Bridge
import SwiftUI

struct ProgressCountView: View {
  let progress: SessionProgress

  var body: some View {
    let completed = Int(clamping: progress.completed)
    let total = Int(clamping: progress.total)

    Text("\(completed) / \(total)")
      .accessibilityLabel(Text("\(completed) of \(total)"))
  }
}
