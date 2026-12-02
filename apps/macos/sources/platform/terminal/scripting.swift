import Carbon
import Foundation

public struct AppleScriptAutomation: TerminalAutomation {
  public init() {}

  public func run(_ script: TerminalScript, arguments: [String]) -> AutomationOutcome {
    let target = NSAppleEventDescriptor(bundleIdentifier: script.bundleIdentifier)
    let permission = AEDeterminePermissionToAutomateTarget(
      target.aeDesc, AEEventClass(typeWildCard), AEEventID(typeWildCard), true)
    guard permission == OSStatus(noErr) else {
      return permission == OSStatus(errAEEventNotPermitted) ? .refused : .missed
    }
    let compiled = NSAppleScript(source: script.source)
    var error: NSDictionary?
    guard let compiled, compiled.compileAndReturnError(&error) else { return .missed }
    let result = compiled.executeAppleEvent(
      Self.call(script.handler, with: arguments), error: &error)
    if let number = error?[NSAppleScript.errorNumber] as? Int {
      return number == errAEEventNotPermitted ? .refused : .missed
    }
    return result.booleanValue ? .reached : .missed
  }

  static func call(_ handler: String, with arguments: [String]) -> NSAppleEventDescriptor {
    let event = NSAppleEventDescriptor(
      eventClass: AEEventClass(kASAppleScriptSuite),
      eventID: AEEventID(kASSubroutineEvent),
      targetDescriptor: .currentProcess(),
      returnID: AEReturnID(kAutoGenerateReturnID),
      transactionID: AETransactionID(kAnyTransactionID)
    )
    let parameters = NSAppleEventDescriptor.list()
    for (index, argument) in arguments.enumerated() {
      parameters.insert(NSAppleEventDescriptor(string: argument), at: index + 1)
    }
    event.setParam(
      NSAppleEventDescriptor(string: handler), forKeyword: AEKeyword(keyASSubroutineName))
    event.setParam(parameters, forKeyword: AEKeyword(keyDirectObject))
    return event
  }
}
