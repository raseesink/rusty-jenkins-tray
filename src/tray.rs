//! Shared RGBA tray presentation. Native adapters own installation and timing.

use crate::{BuildResult, BuildStatus, polling::JobView};

pub const ICON_SIZE: usize = 32;
pub const FRAME_INTERVAL_MS: u64 = 125;

pub(crate) fn result_label(result: BuildResult) -> &'static str {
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
    let clean = path.chars().map(clean_display_char);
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

/// Keep names on one line and prevent embedded directional formatting.
pub(crate) fn clean_display_char(ch: char) -> char {
    if ch.is_control()
        || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    {
        ' '
    } else {
        ch
    }
}

pub const FRAME_COUNT: u64 = 16;

pub(crate) fn frame_index(status: BuildStatus, elapsed_ms: u64) -> u64 {
    if status.building {
        (elapsed_ms / FRAME_INTERVAL_MS) % FRAME_COUNT
    } else {
        0
    }
}

type Point = (f32, f32);
type Color = [u8; 3];

const INK: Color = [28, 37, 51];
const WHITE: Color = [255, 255, 255];

fn near_stroke((x, y): Point, points: &[Point]) -> bool {
    points.windows(2).any(|pair| {
        let (ax, ay) = pair[0];
        let dx = pair[1].0 - ax;
        let dy = pair[1].1 - ay;
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        distance_squared(x - ax - t * dx, y - ay - t * dy) <= 1.4 * 1.4
    })
}

fn distance_squared(x: f32, y: f32) -> f32 {
    x * x + y * y
}

fn health_color(result: BuildResult, point: Point) -> Color {
    let (face, stroke, points, dot): (Color, Color, &[Point], Option<Point>) = match result {
        BuildResult::Successful => (
            [22, 131, 76],
            WHITE,
            &[(-4.4, 0.0), (-1.5, 3.2), (4.5, -3.4)],
            None,
        ),
        BuildResult::Unstable => (
            [234, 179, 8],
            INK,
            &[(0.0, -4.5), (0.0, 0.5)],
            Some((0.0, 4.6)),
        ),
        BuildResult::Failed => ([199, 52, 68], WHITE, &[(-3.6, -3.6), (3.6, 3.6)], None),
        _ => (
            [107, 114, 128],
            WHITE,
            &[
                (-2.8, -3.2),
                (-1.7, -4.5),
                (1.8, -4.5),
                (3.0, -3.2),
                (3.0, -1.8),
                (0.0, 0.5),
            ],
            Some((0.0, 4.6)),
        ),
    };
    let on_glyph = near_stroke(point, points)
        || (result == BuildResult::Failed && near_stroke(point, &[(3.6, -3.6), (-3.6, 3.6)]))
        || dot.is_some_and(|(x, y)| distance_squared(point.0 - x, point.1 - y) <= 1.45 * 1.45);
    if on_glyph { stroke } else { face }
}

fn ring_face(x: f32, y: f32, phase: f32) -> Color {
    // A broad cosine highlight reaches its baseline gradually at both ends.
    let highlight = (y.atan2(x) - phase).cos().max(0.0).powi(2);
    let lift = (highlight * 111.0).round() as u8;
    [
        127 + lift,
        154 + (u16::from(lift) * 3 / 4) as u8,
        179 + lift / 2,
    ]
}

fn icon_sample(status: BuildStatus, x: f32, y: f32, ring: Color) -> Option<Color> {
    let distance = distance_squared(x, y);
    let badge_distance = distance_squared(x - 10.5, y - 10.5);
    if status.stuck && badge_distance <= 4.0 * 4.0 {
        Some(if badge_distance <= 2.8 * 2.8 {
            [245, 158, 11]
        } else {
            INK
        })
    } else if distance <= 10.8 * 10.8 {
        Some(if distance <= 9.8 * 9.8 {
            health_color(status.result, (x, y))
        } else {
            INK
        })
    } else if status.building && (11.6 * 11.6..=15.3 * 15.3).contains(&distance) {
        Some(if (12.4 * 12.4..=14.0 * 14.0).contains(&distance) {
            ring
        } else {
            INK
        })
    } else {
        None
    }
}

/// Render unpremultiplied, row-major RGBA pixels. Idle output is independent of time.
pub fn icon_rgba(status: BuildStatus, elapsed_ms: u64) -> Vec<u8> {
    const OFFSETS: [f32; 4] = [0.125, 0.375, 0.625, 0.875];
    let phase = frame_index(status, elapsed_ms) as f32 * std::f32::consts::TAU / FRAME_COUNT as f32;
    let mut pixels = vec![0; ICON_SIZE * ICON_SIZE * 4];
    for (index, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (index % ICON_SIZE) as f32 - 16.0;
        let y = (index / ICON_SIZE) as f32 - 16.0;
        let ring = ring_face(x + 0.5, y + 0.5, phase);
        let mut sum = [0_u16; 3];
        let mut covered = 0;
        for dy in OFFSETS {
            for dx in OFFSETS {
                if let Some(color) = icon_sample(status, x + dx, y + dy, ring) {
                    for (sum, channel) in sum.iter_mut().zip(color) {
                        *sum += u16::from(channel);
                    }
                    covered += 1;
                }
            }
        }
        for (channel, sum) in pixel.iter_mut().zip(sum) {
            *channel = (sum / covered.max(1)) as u8;
        }
        pixel[3] = (covered * 255 / 16) as u8;
    }
    pixels
}
