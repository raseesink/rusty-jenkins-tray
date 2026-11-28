//! Shared RGBA tray presentation. Native adapters own installation and timing.

use crate::{BuildResult, BuildStatus, polling::JobView};

pub const ICON_SIZE: usize = 32;
pub const FRAME_INTERVAL_MS: u64 = 125;

fn result_label(result: BuildResult) -> &'static str {
    match result {
        BuildResult::Unknown => "Unknown",
        BuildResult::Disabled => "Disabled",
        BuildResult::Aborted => "Aborted",
        BuildResult::Successful => "Successful",
        BuildResult::Indeterminate => "Indeterminate",
        BuildResult::Unstable => "Unstable",
        BuildResult::Failed => "Failed",
    }
}

/// Human-readable aggregate health and activity.
pub fn tooltip(status: BuildStatus) -> String {
    format!("Jenkins: {}", status_text(status))
}

pub(crate) fn status_text(status: BuildStatus) -> String {
    let mut text = result_label(status.result).to_owned();
    if status.building {
        text.push_str(" | Building");
    }
    if status.stuck {
        text.push_str(" | Stuck");
    }
    text
}

#[derive(Clone, Copy)]
struct TrayJob<'a> {
    view: &'a JobView,
    status: BuildStatus,
}
impl TrayJob<'_> {
    fn rank(self) -> (BuildResult, bool, bool) {
        (self.status.result, self.status.stuck, self.status.building)
    }

    fn label(self) -> &'static str {
        if self.status.stuck {
            "Stuck"
        } else if self.status.result > BuildResult::Successful {
            result_label(self.status.result)
        } else {
            "Building"
        }
    }
}

#[derive(Default)]
pub(crate) struct JobSummary<'a> {
    jobs: [Option<TrayJob<'a>>; 2],
    count: usize,
}
impl<'a> JobSummary<'a> {
    pub(crate) fn observe(&mut self, view: &'a JobView, status: BuildStatus) {
        if status.result <= BuildResult::Successful && !status.building && !status.stuck {
            return;
        }
        self.count += 1;
        let candidate = TrayJob { view, status };
        if let Some(index) = self
            .jobs
            .iter()
            .position(|slot| slot.is_none_or(|current| candidate.rank() > current.rank()))
        {
            self.jobs[index..].rotate_right(1);
            self.jobs[index] = Some(candidate);
        }
    }

    pub(crate) fn tooltip(&self, status: BuildStatus) -> String {
        const LIMIT: usize = 127;
        let mut text = tooltip(status);
        let jobs = self.jobs.iter().flatten();
        let visible = self.count.min(self.jobs.len());
        if visible == 0 {
            return text;
        }
        let extra = self.count - visible;
        let suffix = if extra > 0 {
            format!("\n+{extra} more")
        } else {
            String::new()
        };
        let label_units: usize = jobs.clone().map(|job| job.label().len() + 4).sum();
        let path_budget =
            (LIMIT - text.encode_utf16().count() - label_units - suffix.len()) / visible;
        for job in jobs {
            text.push('\n');
            text.push_str(job.label());
            text.push_str(" · ");
            append_path(&mut text, &job.view.path.join(" / "), path_budget);
        }
        text.push_str(&suffix);
        text
    }
}

fn append_path(text: &mut String, path: &str, limit: usize) {
    let clean = path.chars().map(|ch| {
        if ch.is_control()
            || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            ' '
        } else {
            ch
        }
    });
    let truncated = clean.clone().map(char::len_utf16).sum::<usize>() > limit;
    let mut left = limit - usize::from(truncated);
    for ch in clean {
        let width = ch.len_utf16();
        if left < width {
            break;
        }
        text.push(ch);
        left -= width;
    }
    if truncated {
        text.push('…');
    }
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
