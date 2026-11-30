import CoreGraphics
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data("\(message)\n".utf8))
    exit(1)
}

let pid = Int(CommandLine.arguments[1])!
let normalLayer = Int(CGWindowLevelForKey(.normalWindow))

func previewViewports() -> [[String: Any]] {
    guard let windows = CGWindowListCopyWindowInfo(.optionAll, kCGNullWindowID)
        as? [[String: Any]] else {
        fail("WindowServer window list is unavailable")
    }
    return windows.filter { window in
        guard (window[kCGWindowOwnerPID as String] as? Int) == pid,
              (window[kCGWindowLayer as String] as? Int) == normalLayer,
              let bounds = window[kCGWindowBounds as String] as? NSDictionary,
              let rect = CGRect(dictionaryRepresentation: bounds) else {
            return false
        }
        // Ignore the smaller AppKit helper windows.
        return rect.width >= 640 && rect.height >= 420
    }
}

let clock = ContinuousClock()
let started = clock.now
// The preview must remain active past the native smoke watchdog (20 seconds).
let deadline = started + .seconds(21)
var observedViewport = false
repeat {
    let viewports = previewViewports()
    if viewports.contains(where: { $0[kCGWindowIsOnscreen as String] as? Bool == true }) {
        fail("The background preview has an onscreen window")
    }
    observedViewport = observedViewport || !viewports.isEmpty
    Thread.sleep(forTimeInterval: clock.now - started < .seconds(2) ? 0.02 : 0.1)
} while clock.now < deadline
guard observedViewport else {
    fail("WindowServer does not report the preview viewport")
}
