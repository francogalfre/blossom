import SwiftUI

enum SpokenAnnouncement {
  static func sentence(_ title: String, _ detail: String) -> String {
    String(localized: "\(title). \(detail)")
  }

  static func post(_ title: String, _ detail: String) {
    AccessibilityNotification.Announcement(sentence(title, detail)).post()
  }
}
