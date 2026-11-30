//! Read-only overview of the effective jobs behind the native tray.
use super::{Desktop, details, status_color, typography};
use crate::{BuildResult, tray};
use eframe::egui::{self, RichText};
use std::collections::BTreeMap;

impl Desktop {
    pub(super) fn show_build_status(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(24))
            .show(ui, |ui| {
                if ui.button("Back").clicked() {
                    self.build_status_open = false;
                    return;
                }
                ui.label(typography::heading(ui, "Build status", 25.0));

                let mut groups = BTreeMap::<_, Vec<_>>::new();
                for (key, view, status) in self.policy.tray_jobs() {
                    let status = self.effective_status(status);
                    groups
                        .entry(status.result)
                        .or_default()
                        .push((key, view, status));
                }
                if groups.is_empty() {
                    ui.label("No build observations yet.");
                    return;
                }

                let stale = self.worker_failed
                    || self.report.as_ref().is_some_and(|report| report.cancelled);
                egui::ScrollArea::vertical()
                    .id_salt("build_status_page")
                    .show(ui, |ui| {
                        for (result, jobs) in groups.into_iter().rev() {
                            ui.add_space(8.0);
                            ui.heading(
                                RichText::new(tray::result_label(result))
                                    .color(status_color(result, self.dark)),
                            );
                            for (key, view, status) in jobs {
                                let controller = self.configuration.servers().get(&key.controller);
                                ui.horizontal_wrapped(|ui| {
                                    let path: String = view
                                        .path
                                        .join(" / ")
                                        .chars()
                                        .map(tray::clean_display_char)
                                        .collect();
                                    ui.strong(path);
                                    let name: String = controller
                                        .map_or("Unknown controller", |server| {
                                            server.display_name.as_str()
                                        })
                                        .chars()
                                        .map(tray::clean_display_char)
                                        .collect();
                                    ui.weak(name);
                                    if status.building {
                                        ui.label("Building");
                                    }
                                    if status.stuck {
                                        ui.label("Stuck");
                                    }
                                    if stale || view.error.is_some() {
                                        ui.label("Stale");
                                    }
                                });
                                if controller.is_some() {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&key.controller).small().weak(),
                                        )
                                        .wrap(),
                                    );
                                }
                                if matches!(result, BuildResult::Failed | BuildResult::Unstable)
                                    && let Some(history) = details::last_failure_culprits(view)
                                {
                                    ui.indent(
                                        ("last-failure", &key.controller, &key.relative_url),
                                        |ui| {
                                            ui.label(history.title);
                                            for line in history.lines {
                                                ui.label(line);
                                            }
                                        },
                                    );
                                }
                                ui.add_space(6.0);
                            }
                        }
                    });
            });
    }
}
