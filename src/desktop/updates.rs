use super::*;
use crate::release::service::State;

impl Desktop {
    pub fn request_download(&mut self) -> bool {
        if self.quitting {
            return false;
        }
        let Some(release) = self.updates.release() else {
            return false;
        };
        self.downloads
            .request(release, self.download_destination.clone().into())
    }

    pub(super) fn update_check_button(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.add_enabled(
            !self.quitting && self.updates.can_check(),
            egui::Button::new("Check for updates"),
        )
    }

    pub(super) fn update_status_link(&self, ui: &mut egui::Ui) -> bool {
        let label = match self.updates.state() {
            State::Unconfigured => "Updates unconfigured",
            State::ConfigurationError => "Update configuration invalid",
            State::Checking => "Checking for updates…",
            State::Current => "No newer compatible release",
            State::Available => "Update available",
            State::Failed(_) => "Update check failed",
            State::Idle | State::Stopped => return false,
        };
        ui.link(RichText::new(label).small().underline())
            .on_hover_text("View application update details")
            .clicked()
    }

    pub(super) fn show_updates(&mut self, ui: &mut egui::Ui, reveal: bool) {
        ui.separator();
        let heading = ui.heading("Application updates");
        if reveal {
            heading.scroll_to_me_animation(
                Some(egui::Align::Min),
                egui::style::ScrollAnimation::none(),
            );
        }
        let message = self.updates.message();
        if matches!(
            self.updates.state(),
            State::Failed(_) | State::ConfigurationError
        ) {
            ui.colored_label(ui.visuals().error_fg_color, message);
        } else {
            ui.label(message);
        }
        if self.update_check_button(ui).clicked() {
            self.updates.request();
        }
        ui.label(if self.configuration.automatic_update_checks() {
            "Automatic update checks are enabled for configured builds."
        } else {
            "Automatic update checks are disabled. You can still check manually."
        });
        ui.label("Accepted checks finish normally. Checks do not download or install updates.");
        self.show_download(ui);
        self.show_package_inspection(ui);
    }

    fn show_download(&mut self, ui: &mut egui::Ui) {
        use crate::release::download::State;
        if self.updates.release().is_some() {
            ui.separator();
            ui.label(
                "Save the verified update archive to an unused .zip file in an existing folder.",
            );
            let label = ui.label("Archive destination");
            ui.add(
                egui::TextEdit::singleline(&mut self.download_destination)
                    .desired_width(f32::INFINITY)
                    .char_limit(4096)
                    .hint_text("Absolute path ending in .zip"),
            )
            .labelled_by(label.id);
            if ui
                .add_enabled(
                    !self.quitting && self.downloads.can_start(),
                    egui::Button::new("Download verified archive"),
                )
                .clicked()
            {
                self.request_download();
            }
        }
        if let (Some(version), Some(path)) =
            (self.downloads.version(), self.downloads.destination())
        {
            ui.label(format!("Archive {version} · {}", path.display()));
        }
        match self.downloads.state() {
            State::Downloading => {
                ui.label("Downloading verified archive…");
                if ui
                    .add_enabled(!self.quitting, egui::Button::new("Cancel download"))
                    .clicked()
                {
                    self.downloads.cancel();
                }
            }
            State::Cancelling => {
                ui.label("Cancellation requested. Waiting for the transfer to finish; an already saved file may remain.");
            }
            State::Saved => {
                ui.label("Verified archive saved. No installation has been performed.");
            }
            State::Failed(error) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("Archive download failed. {error}"),
                );
            }
            State::Idle | State::Stopped => {}
        }
        if self.updates.release().is_some() || self.downloads.state() != State::Idle {
            ui.label("Downloads verify signed size and SHA-256. They do not verify OS signing or install the app. Cancellation is cooperative; a completed archive may remain.");
        }
    }

    fn show_package_inspection(&mut self, ui: &mut egui::Ui) {
        use crate::release::{
            Target,
            download::{InspectionState, State},
        };
        if self.downloads.state() != State::Saved {
            return;
        }
        if ui
            .add_enabled(
                !self.quitting && self.downloads.can_inspect(),
                egui::Button::new("Inspect saved package"),
            )
            .clicked()
        {
            self.downloads.inspect();
        }
        if self.downloads.publisher_configured() {
            if ui
                .add_enabled(
                    !self.quitting && self.downloads.can_check_publisher(),
                    egui::Button::new("Check saved publisher"),
                )
                .on_hover_text("Checks the prepared copy using the system trust policy. The OS may use the network.")
                .clicked()
            {
                self.downloads.check_publisher();
            }
        } else {
            ui.label("Publisher trust is unconfigured for this build.");
        }
        let publisher = self.downloads.publisher_inspection();
        match self.downloads.inspection() {
            InspectionState::Idle => {}
            InspectionState::Inspecting => {
                let (message, cancel) = if publisher {
                    ("Checking saved publisher…", "Cancel publisher check")
                } else {
                    ("Inspecting saved package…", "Cancel inspection")
                };
                ui.label(message);
                if ui
                    .add_enabled(!self.quitting, egui::Button::new(cancel))
                    .clicked()
                {
                    self.downloads.cancel();
                }
            }
            InspectionState::Cancelling => {
                ui.label(if publisher {
                    "Cancellation requested. Waiting for publisher verification to finish."
                } else {
                    "Cancellation requested. Waiting for package inspection to finish."
                });
            }
            InspectionState::Passed(summary) => {
                let platform = match summary.target {
                    Target::MacArm64 => "macOS (Apple silicon)",
                    Target::MacX64 => "macOS (Intel)",
                    Target::WindowsX64 => "Windows x64",
                };
                ui.label(format!(
                    "Package {} · {platform} · {} ZIP entries",
                    summary.version, summary.entries
                ));
                ui.label(if publisher {
                    "Publisher matched the pinned identity at check time."
                } else {
                    "Package structure verified at inspection time. Publisher signing and installation are separate."
                });
            }
            InspectionState::Failed(error) => {
                let operation = if publisher {
                    "Publisher check"
                } else {
                    "Package inspection"
                };
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("{operation} failed. {error}"),
                );
            }
        }
    }
}
