use super::*;

pub(super) enum View {
    Overview,
    UpdateDetails { reset_scroll: bool },
}

impl Desktop {
    pub fn support_report(&self) -> String {
        self.journal.report(
            self.configuration.servers().len(),
            self.configuration
                .servers()
                .values()
                .map(|s| s.selected.len())
                .sum(),
        )
    }

    pub(super) fn dismiss_transient(&mut self) {
        self.job_menu = super::job_actions::Menu::default();
        self.abort_confirmation = None;
        self.queue_confirmation = None;
        if let Some(builds) = &mut self.builds {
            builds.options.close();
        }
        if let Some(settings) = &mut self.settings {
            settings.import.cancel();
            settings.cancel_remove();
            settings.authentication.clear_draft();
        }
        if let Some(login) = &mut self.login {
            login.dismiss();
        }
    }

    pub(super) fn navigate_page(&mut self, destination: Action, ctx: &egui::Context) {
        self.action(Action::Open, ctx);
        if destination == Action::Settings && self.settings.is_none() {
            return;
        }
        self.build_status_open = false;
        if self
            .settings
            .as_ref()
            .is_some_and(|settings| settings.import.committing())
        {
            self.settings_open = true;
            self.about_open = false;
            return;
        }
        self.dismiss_transient();
        match destination {
            Action::Settings => {
                self.settings_open = true;
                self.about_open = false;
            }
            Action::About => {
                self.copy_requested = false;
                self.about_open = true;
                self.about_view = View::Overview;
            }
            _ => self.build_status_open = true,
        }
    }

    pub(super) fn about_button(&mut self, ui: &mut egui::Ui) {
        if ui
            .add_enabled(!self.quitting, egui::Button::new("About"))
            .clicked()
        {
            self.action(Action::About, ui.ctx());
        }
    }

    pub(super) fn show_about(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(24))
            .show(ui, |ui| {
                if ui.button("Back").clicked() {
                    self.about_open = false;
                    return;
                }
                let (updates_first, id_salt) = match &mut self.about_view {
                    View::Overview => (false, "about_page"),
                    View::UpdateDetails { reset_scroll } => {
                        let id_salt = "about_updates";
                        if std::mem::take(reset_scroll) {
                            let id = ui.make_persistent_id(egui::IdSalt::new(id_salt));
                            egui::scroll_area::State::default().store(ui.ctx(), id);
                        }
                        (true, id_salt)
                    }
                };
                egui::ScrollArea::vertical().id_salt(id_salt).show(ui, |ui| {
                    if updates_first {
                        self.show_updates(ui);
                        ui.separator();
                    }
                    ui.label(typography::heading(ui, "Rusty Jenkins Tray", 26.0));
                    for line in crate::diagnostics::metadata().lines().skip(1) {
                        ui.label(line);
                    }
                    ui.separator();
                    ui.heading("Session diagnostics");
                    ui.label("The support report includes platform, version, aggregate counts and up to 64 recent refresh and worker/tray events.");
                    ui.label("It excludes addresses, names, paths, credentials and server responses. This report stays in memory and resets on exit. A separate .startup-journal file beside settings retains lifecycle, terminal service and monitoring read failure observations across restarts.");
                    if ui.button("Copy support report").clicked() {
                        ui.ctx().copy_text(self.support_report());
                        self.copy_requested = true;
                    }
                    if self.copy_requested {
                        ui.label("Copy requested.");
                    }
                    if !updates_first {
                        self.show_updates(ui);
                    }
                    ui.collapsing("Font license (Source Sans 3)", |ui| {
                        ui.label(typography::LICENSE);
                    });
                });
            });
    }
}
