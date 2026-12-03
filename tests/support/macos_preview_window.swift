import CoreGraphics
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data("\(message)\n".utf8))
    exit(1)
}

let pid = Int(CommandLine.arguments[1])!
let normalLayer = Int(CGWindowLevelForKey(.normalWindow))

func hasVisiblePreviewWindow() -> Bool {
    guard let windows = CGWindowListCopyWindowInfo(.optionAll, kCGNullWindowID)
        as? [[String: Any]], !windows.isEmpty else {
        fail("WindowServer window list is unavailable")
    }
    return windows.contains { window in
        guard (window[kCGWindowOwnerPID as String] as? Int) == pid,
              (window[kCGWindowLayer as String] as? Int) == normalLayer,
              (window[kCGWindowIsOnscreen as String] as? Bool) == true,
              let bounds = window[kCGWindowBounds as String] as? NSDictionary,
              let rect = CGRect(dictionaryRepresentation: bounds) else {
            return false
        }
        return !rect.isEmpty
    }
}

let clock = ContinuousClock()
let started = clock.now
// The preview must remain active past the native smoke watchdog (20 seconds).
let deadline = started + .seconds(21)
// A hidden launch may register a normal window after reveal. The native smoke
// separately opens the background viewport and renders both capture themes.
repeat {
    if hasVisiblePreviewWindow() {
        fail("The background preview has an onscreen window")
    }
    Thread.sleep(forTimeInterval: clock.now - started < .seconds(2) ? 0.02 : 0.1)
} while clock.now < deadline
