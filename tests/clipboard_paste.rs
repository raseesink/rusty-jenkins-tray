use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::desktop::settings::ControllerSettings;

const URL: &str = "https://clipboard-fixture.invalid/jenkins/";

fn paste_draft(label: &str, text: &str) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let editor = ControllerSettings::open(&path).unwrap();
    let mut harness = Harness::new_ui_state(
        |ui, editor: &mut ControllerSettings| {
            editor.show(ui);
        },
        editor,
    );
    harness.get_by_label(label).click();
    harness.run();
    harness.event(egui::Event::Paste(text.to_owned()));
    harness.run();
    if label == "Server URL" {
        assert_eq!(harness.state().url, text);
        assert!(harness.state().name.is_empty());
    } else {
        assert_eq!(harness.state().name, text);
        assert!(harness.state().url.is_empty());
    }
    assert!(harness.state().configuration().servers().is_empty());
    assert!(!path.exists(), "paste must not persist or submit the draft");
}

#[test]
fn focused_server_fields_accept_paste_without_saving() {
    paste_draft("Server URL", URL);
    paste_draft("Server name", "Clipboard fixture");
}

#[test]
fn normal_application_graph_includes_the_native_clipboard_backend() {
    let result = std::process::Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree",
            "--locked",
            "--offline",
            "--edges",
            "normal",
            "--prefix",
            "none",
            "-i",
            "arboard",
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "normal application graph lacks the arboard OS clipboard backend"
    );
    let graph = String::from_utf8(result.stdout).unwrap();
    assert!(graph.contains("egui-winit v0.37.0"));
    assert!(graph.contains("eframe v0.37.0"));
    assert!(graph.contains("rusty-jenkins-tray v"));
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "run through scripts/test-macos-clipboard.applescript, which preserves and seeds the system clipboard"]
fn native_clipboard_reaches_url_draft() {
    let ctx = egui::Context::default();
    let creation = eframe::CreationContext::_new_kittest(ctx.clone());
    let mut adapter =
        egui_winit::State::new(ctx, egui::ViewportId::ROOT, &creation, None, None, None);
    let actual = adapter.clipboard_text();
    assert!(
        actual.as_deref() == Some(URL),
        "native adapter did not read the external OS clipboard fixture"
    );
    paste_draft("Server URL", actual.as_deref().unwrap());
}
