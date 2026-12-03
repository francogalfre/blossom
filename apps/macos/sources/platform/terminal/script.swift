public enum TerminalScript: Sendable, CaseIterable {
  case terminal
  case iterm
  case ghostty

  var handler: String { "jump" }

  var bundleIdentifier: String {
    switch self {
    case .terminal: "com.apple.Terminal"
    case .iterm: "com.googlecode.iterm2"
    case .ghostty: "com.mitchellh.ghostty"
    }
  }

  var source: String {
    switch self {
    case .terminal:
      """
      on jump(device)
        set terminalApplication to application id "com.apple.Terminal"
        if not (running of terminalApplication) then return false
        tell terminalApplication
          with timeout of 5 seconds
            repeat with candidateWindow in every «class cwin»
              repeat with candidateTab in every «class ttab» of candidateWindow
                if «property ttty» of candidateTab is device then
                  set «property tcnt» of candidateWindow to candidateTab
                  set «property pidx» of candidateWindow to 1
                  activate
                  return true
                end if
              end repeat
            end repeat
          end timeout
        end tell
        return false
      end jump
      """
    case .iterm:
      """
      on jump(device, uniqueIdentifier)
        set terminalApplication to application id "com.googlecode.iterm2"
        if not (running of terminalApplication) then return false
        tell terminalApplication
          with timeout of 5 seconds
            repeat with candidateWindow in every «class cwin»
              repeat with candidateTab in every «class Trmt» of candidateWindow
                repeat with candidateSession in every «class Trms» of candidateTab
                  set isTheDevice to «property Stty» of candidateSession is device
                  set isTheSession to uniqueIdentifier is not "" and «property Uniq» of candidateSession is uniqueIdentifier
                  if isTheDevice or isTheSession then
                    «event Itrmslct» candidateWindow
                    «event Itrmslct» candidateTab
                    «event Itrmslct» candidateSession
                    activate
                    return true
                  end if
                end repeat
              end repeat
            end repeat
          end timeout
        end tell
        return false
      end jump
      """
    case .ghostty:
      """
      on jump(device)
        set terminalApplication to application id "com.mitchellh.ghostty"
        if not (running of terminalApplication) then return false
        tell terminalApplication
          with timeout of 5 seconds
            repeat with candidateTerminal in every «class Gtrm»
              if «property Gtty» of candidateTerminal is device then
                «event GhstFcus» candidateTerminal
                activate
                return true
              end if
            end repeat
          end timeout
        end tell
        return false
      end jump
      """
    }
  }
}
