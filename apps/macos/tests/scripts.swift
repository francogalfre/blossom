import Foundation
import Testing

@testable import Platform

struct TerminalScriptTests {
  @Test(arguments: TerminalScript.allCases)
  func everyScriptCompilesWithoutTheApplicationItNames(script: TerminalScript) throws {
    var error: NSDictionary?
    let compiled = try #require(NSAppleScript(source: script.source))

    let isCompiled = compiled.compileAndReturnError(&error)

    #expect(isCompiled, "\(String(describing: error))")
    #expect(script.source.contains("on \(script.handler)("))
    #expect(script.source.contains("application id \"\(script.bundleIdentifier)\""))
  }

  @Test func aValueReachesTheHandlerAsTextAndIsNeverRunAsScript() throws {
    let hostile = [
      "/dev/ttys004\" & (do shell script \"touch /tmp/blossom-injected\") & \"",
      "\"\nend jump\non run\n  do shell script \"touch /tmp/blossom-injected\"",
      "«event sysoexec» \"touch /tmp/blossom-injected\"",
    ]
    let echo = try #require(
      NSAppleScript(
        source: """
          on jump(device, other)
            return device & "|" & other
          end jump
          """))
    var error: NSDictionary?
    #expect(echo.compileAndReturnError(&error))

    for value in hostile {
      let result = echo.executeAppleEvent(
        AppleScriptAutomation.call("jump", with: [value, "second"]), error: &error)

      #expect(error == nil)
      #expect(result.stringValue == "\(value)|second")
    }
    #expect(!FileManager.default.fileExists(atPath: "/tmp/blossom-injected"))
  }
}
