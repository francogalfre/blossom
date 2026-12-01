import SwiftUI

enum SpokenAnnouncement {
  static func sentence(_ title: String, _ detail: String) -> String {
    String(localized: "\(title). \(detail)")
  }

  static func post(_ title: String, _ detail: String) {
    say(sentence(title, detail))
  }

  static func say(_ sentence: String) {
    AccessibilityNotification.Announcement(sentence).post()
  }
}
