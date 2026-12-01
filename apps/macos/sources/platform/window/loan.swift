import AppKit

struct KeyboardLoan {
  private weak var lender: NSWindow?

  mutating func take(
    from keyWindow: NSWindow?,
    isApplicationActive: Bool,
    for borrower: NSWindow
  ) {
    lender = isApplicationActive && keyWindow !== borrower ? keyWindow : nil
  }

  mutating func giveBack() -> NSWindow? {
    defer { lender = nil }
    return lender
  }
}
