//! Shared RGBA tray presentation. Native adapters own installation and timing.

use crate::{BuildResult, BuildStatus};

pub const ICON_SIZE: usize = 32;
pub const FRAME_INTERVAL_MS: u64 = 125;

/// Human-readable health and activity, kept short for native tray tooltips.
pub fn tooltip(status: BuildStatus) -> String {
    let label = match status.result {
        BuildResult::Unknown => "Unknown",
        BuildResult::Disabled => "Disabled",
        BuildResult::Aborted => "Aborted",
        BuildResult::Successful => "Successful",
        BuildResult::Indeterminate => "Indeterminate",
        BuildResult::Unstable => "Unstable",
        BuildResult::Failed => "Failed",
    };
    let mut text = format!("Jenkins: {label}");
    if status.building {
        text.push_str(" | Building");
    }
    if status.stuck {
        text.push_str(" | Stuck");
    }
    text
}

/// Render unpremultiplied, row-major RGBA pixels. Elapsed time is milliseconds
/// since the caller's animation epoch; idle output is independent of time.
pub fn icon_rgba(status: BuildStatus, elapsed_ms: u64) -> Vec<u8> {
    let (color, glyph) = match status.result {
        BuildResult::Successful => ([34, 197, 94, 255], [0, 1, 1, 18, 20, 8, 0]),
        BuildResult::Unstable => ([234, 179, 8, 255], [4, 4, 4, 4, 4, 0, 4]),
        BuildResult::Failed => ([239, 68, 68, 255], [17, 17, 10, 4, 10, 17, 17]),
        _ => ([107, 114, 128, 255], [14, 17, 1, 2, 4, 0, 4]),
    };
    let orbit = [
        (15, 2),
        (24, 6),
        (28, 15),
        (24, 24),
        (15, 28),
        (6, 24),
        (2, 15),
        (6, 6),
    ];
    let (dot_x, dot_y) = orbit[((elapsed_ms / FRAME_INTERVAL_MS) % 8) as usize];
    let mut pixels = vec![0; ICON_SIZE * ICON_SIZE * 4];
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let dx = x as i32 - 15;
            let dy = y as i32 - 15;
            let on_health_disk = dx * dx + dy * dy <= 121;
            let mut pixel = [0, 0, 0, 0];
            if on_health_disk {
                pixel = color;
            }
            if (10..20).contains(&x)
                && (8..22).contains(&y)
                && glyph[(y - 8) / 2] & (1 << (4 - (x - 10) / 2)) != 0
            {
                pixel = [255, 255, 255, 255];
            }
            let orbit_dx = x as i32 - dot_x;
            let orbit_dy = y as i32 - dot_y;
            if status.building && !on_health_disk && orbit_dx * orbit_dx + orbit_dy * orbit_dy <= 4
            {
                pixel = [255, 255, 255, 255];
            }
            if status.stuck && (24..30).contains(&x) && (24..30).contains(&y) {
                pixel = [245, 158, 11, 255];
            }
            let offset = (y * ICON_SIZE + x) * 4;
            pixels[offset..offset + 4].copy_from_slice(&pixel);
        }
    }
    pixels
}
