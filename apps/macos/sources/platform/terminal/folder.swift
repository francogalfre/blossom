import Darwin
import Foundation

enum ProcessFolder {
  static func of(_ process: Int32, controlledBy device: String) -> URL? {
    guard process > 0, TerminalValues.isPseudoTerminal(device) else { return nil }
    var information = proc_bsdinfo()
    let informationSize = Int32(MemoryLayout<proc_bsdinfo>.size)
    var terminal = stat()
    guard
      proc_pidinfo(process, PROC_PIDTBSDINFO, 0, &information, informationSize)
        == informationSize,
      information.pbi_uid == getuid(),
      stat(device, &terminal) == 0,
      information.e_tdev == UInt32(bitPattern: terminal.st_rdev)
    else { return nil }
    var paths = proc_vnodepathinfo()
    let pathsSize = Int32(MemoryLayout<proc_vnodepathinfo>.size)
    guard proc_pidinfo(process, PROC_PIDVNODEPATHINFO, 0, &paths, pathsSize) == pathsSize else {
      return nil
    }
    let path = withUnsafeBytes(of: paths.pvi_cdir.vip_path) { bytes in
      String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
    }
    return chosen(path)
  }

  private static func chosen(_ path: String) -> URL? {
    let home = FileManager.default.homeDirectoryForCurrentUser.standardizedFileURL.path
    var isFolder: ObjCBool = false
    guard path.hasPrefix("/"), path != "/", path != home,
      FileManager.default.fileExists(atPath: path, isDirectory: &isFolder), isFolder.boolValue
    else { return nil }
    return URL(fileURLWithPath: path, isDirectory: true)
  }
}
