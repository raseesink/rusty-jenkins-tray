use rusty_jenkins_tray::tray::{icon_rgba, tooltip};
use rusty_jenkins_tray::{BuildResult, BuildStatus};

const CASES: [(BuildResult, &str, [u8; 4]); 7] = [
    (BuildResult::Unknown, "Unknown", [107, 114, 128, 255]),
    (BuildResult::Disabled, "Disabled", [107, 114, 128, 255]),
    (BuildResult::Aborted, "Aborted", [107, 114, 128, 255]),
    (BuildResult::Successful, "Successful", [22, 131, 76, 255]),
    (
        BuildResult::Indeterminate,
        "Indeterminate",
        [107, 114, 128, 255],
    ),
    (BuildResult::Unstable, "Unstable", [234, 179, 8, 255]),
    (BuildResult::Failed, "Failed", [199, 52, 68, 255]),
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
                for frame in 0..16 {
                    let icon = icon_rgba(state(result, building, stuck), frame * 125);
                    assert_eq!(icon.len(), 32 * 32 * 4);
                    for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
                        assert_eq!(pixel(&icon, x, y), [0, 0, 0, 0]);
                    }
                    assert_eq!(pixel(&icon, 15, 7), color);
                    let glyph = if result == BuildResult::Unstable {
                        [28, 37, 51, 255]
                    } else {
                        [255, 255, 255, 255]
                    };
                    assert!(icon.as_chunks::<4>().0.iter().enumerate().any(|(i, p)| {
                        (11..21).contains(&(i % 32)) && (9..23).contains(&(i / 32)) && *p == glyph
                    }));
                    assert_eq!(
                        icon.as_chunks::<4>().0.contains(&[245, 158, 11, 255]),
                        stuck
                    );
                }
            }
        }
    }
}

#[test]
fn idle_badge_has_antialiased_edges_and_every_running_frame_has_a_visible_track() {
    for (result, _, _) in CASES {
        let idle = icon_rgba(state(result, false, false), 0);
        assert!(
            idle.as_chunks::<4>()
                .0
                .iter()
                .any(|p| (1..255).contains(&p[3]))
        );
        for frame in 0..16 {
            let running = icon_rgba(state(result, true, false), frame * 125);
            for (light, dark) in [
                ((15, 2), (15, 1)),
                ((29, 15), (30, 15)),
                ((15, 29), (15, 30)),
                ((2, 15), (1, 15)),
            ] {
                assert_eq!(pixel(&idle, light.0, light.1)[3], 0);
                let face = pixel(&running, light.0, light.1);
                let edge = pixel(&running, dark.0, dark.1);
                assert!(face[3] > 200 && face[0] > 115);
                assert!(edge[3] > 180 && edge[0] < 80);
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
            .enumerate()
            .map(|(i, p)| {
                (11..21).contains(&(i % 32))
                    && (9..23).contains(&(i / 32))
                    && (*p == [255, 255, 255, 255] || *p == [28, 37, 51, 255])
            })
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
fn animation_has_sixteen_frames_fixed_boundaries_and_safe_wraparound() {
    for (result, _, _) in CASES {
        for stuck in [false, true] {
            let status = state(result, true, stuck);
            let frames: Vec<_> = (0..16).map(|i| icon_rgba(status, i * 125)).collect();
            for i in 0..16 {
                assert_eq!(icon_rgba(status, i as u64 * 125 + 124), frames[i]);
                assert_eq!(icon_rgba(status, i as u64 * 125 + 2000), frames[i]);
                for j in i + 1..16 {
                    assert_ne!(frames[i], frames[j]);
                }
            }
            assert_eq!(
                icon_rgba(status, u64::MAX),
                frames[((u64::MAX / 125) % 16) as usize]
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
        for frame in 0..16 {
            let active = icon_rgba(state(result, true, true), frame * 125);
            for y in 0..32 {
                for x in 0..32 {
                    let dx = x as i32 - 15;
                    let dy = y as i32 - 15;
                    if dx * dx + dy * dy <= 81 {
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
