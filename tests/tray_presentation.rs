use rusty_jenkins_tray::tray::{icon_rgba, tooltip};
use rusty_jenkins_tray::{BuildResult, BuildStatus};

const CASES: [(BuildResult, &str, [u8; 4]); 7] = [
    (BuildResult::Unknown, "Unknown", [107, 114, 128, 255]),
    (BuildResult::Disabled, "Disabled", [107, 114, 128, 255]),
    (BuildResult::Aborted, "Aborted", [107, 114, 128, 255]),
    (BuildResult::Successful, "Successful", [34, 197, 94, 255]),
    (
        BuildResult::Indeterminate,
        "Indeterminate",
        [107, 114, 128, 255],
    ),
    (BuildResult::Unstable, "Unstable", [234, 179, 8, 255]),
    (BuildResult::Failed, "Failed", [239, 68, 68, 255]),
];

fn state(result: BuildResult, building: bool, stuck: bool) -> BuildStatus {
    BuildStatus {
        result,
        building,
        stuck,
    }
}

fn pixel(icon: &[u8], x: usize, y: usize) -> &[u8] {
    &icon[(y * 32 + x) * 4..(y * 32 + x + 1) * 4]
}

#[test]
fn every_result_and_activity_has_an_exact_readable_tooltip() {
    for (result, label, _) in CASES {
        for (building, stuck, suffix) in [
            (false, false, ""),
            (true, false, " | Building"),
            (false, true, " | Stuck"),
            (true, true, " | Building | Stuck"),
        ] {
            let text = tooltip(state(result, building, stuck));
            assert_eq!(text, format!("Jenkins: {label}{suffix}"));
            assert!(text.chars().count() < 64);
        }
    }
}

#[test]
fn all_icons_have_health_color_glyphs_and_transparent_corners() {
    for (result, _, color) in CASES {
        for building in [false, true] {
            for stuck in [false, true] {
                for frame in 0..8 {
                    let icon = icon_rgba(state(result, building, stuck), frame * 125);
                    assert_eq!(icon.len(), 32 * 32 * 4);
                    for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
                        assert_eq!(pixel(&icon, x, y), [0, 0, 0, 0]);
                    }
                    assert_eq!(pixel(&icon, 15, 5), color);
                    assert!(icon.as_chunks::<4>().0.contains(&[255, 255, 255, 255]));
                    let badge = if stuck {
                        [245, 158, 11, 255]
                    } else {
                        [0, 0, 0, 0]
                    };
                    assert_eq!(pixel(&icon, 28, 28), badge);
                }
            }
        }
    }
}

#[test]
fn glyphs_distinguish_success_warning_failure_and_unknown_without_color() {
    let masks: Vec<Vec<bool>> = [
        BuildResult::Successful,
        BuildResult::Unstable,
        BuildResult::Failed,
        BuildResult::Unknown,
    ]
    .into_iter()
    .map(|result| {
        icon_rgba(state(result, false, false), 0)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| *p == [255, 255, 255, 255])
            .collect()
    })
    .collect();
    for i in 0..masks.len() {
        for j in i + 1..masks.len() {
            assert_ne!(masks[i], masks[j]);
        }
    }
}

#[test]
fn animation_has_eight_frames_fixed_boundaries_and_safe_wraparound() {
    for (result, _, _) in CASES {
        for stuck in [false, true] {
            let status = state(result, true, stuck);
            let frames: Vec<_> = (0..8).map(|i| icon_rgba(status, i * 125)).collect();
            for i in 0..8 {
                assert_eq!(icon_rgba(status, i as u64 * 125 + 124), frames[i]);
                assert_eq!(icon_rgba(status, i as u64 * 125 + 1000), frames[i]);
                for j in i + 1..8 {
                    assert_ne!(frames[i], frames[j]);
                }
            }
            assert_eq!(
                icon_rgba(status, u64::MAX),
                frames[((u64::MAX / 125) % 8) as usize]
            );
            let idle = state(result, false, stuck);
            assert_eq!(icon_rgba(idle, 0), icon_rgba(idle, u64::MAX));
        }
    }
}

#[test]
fn activity_never_overwrites_the_health_disk_or_glyph() {
    for (result, _, _) in CASES {
        let idle = icon_rgba(state(result, false, false), 0);
        for frame in 0..8 {
            let active = icon_rgba(state(result, true, true), frame * 125);
            for y in 0..32 {
                for x in 0..32 {
                    let dx = x as i32 - 15;
                    let dy = y as i32 - 15;
                    if dx * dx + dy * dy <= 121 {
                        assert_eq!(
                            pixel(&active, x, y),
                            pixel(&idle, x, y),
                            "frame {frame} pixel {x},{y}"
                        );
                    }
                }
            }
        }
    }
}
