//! Explicit CI-only native initialization probe. Never loads app/user state.
use eframe::egui;

struct Probe {
    _tray: tray_icon::TrayIcon,
}
impl eframe::App for Probe {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.label("Isolated native initialization probe");
    }
}
fn main() {
    if !std::env::args_os().any(|argument| argument == "--probe") {
        println!(
            "Native renderer probe not requested; pass --probe for isolated native initialization."
        );
        return;
    }
    let renderer = rusty_jenkins_tray::desktop::platform_renderer();
    println!(
        "Starting isolated {renderer:?} window/tray probe; no application settings or credentials are loaded."
    );
    let result = eframe::run_native(
        "Rusty Jenkins Tray native probe",
        eframe::NativeOptions {
            renderer,
            viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 420.0]),
            ..Default::default()
        },
        Box::new(|_| {
            println!("Renderer initialized; creating isolated tray.");
            tray_icon::TrayIconBuilder::new()
                .with_menu(Box::new(tray_icon::menu::Menu::new()))
                .with_menu_on_left_click(false)
                .with_tooltip("Isolated native probe")
                .build()
                .map(|tray| Box::new(Probe { _tray: tray }) as Box<dyn eframe::App>)
                .map_err(Into::into)
        }),
    );
    if let Err(error) = result {
        // Only this isolated opt-in test emits backend detail; shipping errors stay redacted.
        eprintln!("Isolated native initialization failed: {error:?}");
        std::process::exit(1);
    }
    println!("Isolated native initialization completed.");
}
