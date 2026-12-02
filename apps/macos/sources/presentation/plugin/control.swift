import Bridge

enum PluginControl: Equatable {
  case button(PluginButton)
  case link(PluginLink)

  static func controls(of blocks: [PluginBlock]) -> [PluginControl] {
    blocks.flatMap { block -> [PluginControl] in
      switch block {
      case .buttons(let buttons): buttons.map(PluginControl.button)
      case .links(let links): links.map(PluginControl.link)
      case .rows, .chips, .code, .meters, .timers: []
      }
    }
  }

  static func runs(_ controls: [PluginControl]) -> Bool {
    controls.contains { control in
      if case .button = control { return true }
      return false
    }
  }
}
