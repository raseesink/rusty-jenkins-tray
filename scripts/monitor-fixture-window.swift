import CoreGraphics
import Foundation

guard let pid = Int(CommandLine.arguments[1]),
      let windows = CGWindowListCopyWindowInfo(.optionAll, kCGNullWindowID)
        as? [[String: Any]]
else {
    FileHandle.standardError.write(Data("WindowServer window list is unavailable.\n".utf8))
    exit(1)
}

let normalLayer = Int(CGWindowLevelForKey(.normalWindow))
let fixture = windows.compactMap { window -> [String: Any]? in
    guard window[kCGWindowOwnerPID as String] as? Int == pid,
          window[kCGWindowLayer as String] as? Int == normalLayer,
          let id = window[kCGWindowNumber as String] as? Int,
          let bounds = window[kCGWindowBounds as String] as? NSDictionary,
          let rect = CGRect(dictionaryRepresentation: bounds),
          rect.width >= 640 && rect.height >= 420
    else {
        return nil
    }
    return ["id": id, "onscreen": window[kCGWindowIsOnscreen as String] as? Bool ?? false,
            "width": Int(rect.width), "height": Int(rect.height)]
}
print(String(decoding: try JSONSerialization.data(withJSONObject: fixture), as: UTF8.self))
