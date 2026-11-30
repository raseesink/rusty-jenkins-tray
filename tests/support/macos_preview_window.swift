import CoreGraphics
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data("\(message)\n".utf8))
    exit(1)
}

let pid = Int(CommandLine.arguments[1])!
guard let windows = CGWindowListCopyWindowInfo(.optionAll, kCGNullWindowID)
    as? [[String: Any]] else {
    fail("WindowServer window list is unavailable")
}
let normalLayer = Int(CGWindowLevelForKey(.normalWindow))
let viewports = windows.filter { window in
    guard (window[kCGWindowOwnerPID as String] as? Int) == pid,
          (window[kCGWindowLayer as String] as? Int) == normalLayer,
          let bounds = window[kCGWindowBounds as String] as? NSDictionary,
          let rect = CGRect(dictionaryRepresentation: bounds) else {
        return false
    }
    // Ignore the smaller AppKit helper windows.
    return rect.width >= 640 && rect.height >= 420
}
guard !viewports.isEmpty else {
    fail("WindowServer does not report the preview viewport")
}
guard !viewports.contains(where: { $0[kCGWindowIsOnscreen as String] as? Bool == true }) else {
    fail("The background preview has an onscreen window")
}
