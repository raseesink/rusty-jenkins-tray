use super::*;
use crate::jenkins::JobEntry;
use std::{collections::BTreeMap, sync::mpsc::TryRecvError};
impl ControllerSettings {
    /// Deselect the saved card identity without changing the editor's controller or drafts.
    pub fn stop_monitoring(&mut self, key: &crate::polling::JobKey) -> Result<bool, SettingsError> {
        let Some(path) = self
            .configuration()
            .servers()
            .get(&key.controller)
            .and_then(|server| server.selected.get(&key.relative_url))
        else {
            return Ok(false);
        };
        let job = DiscoveredJob {
            path: path.clone(),
            job: JobEntry {
                name: String::new(),
                url: format!("{}{}", key.controller, key.relative_url),
                class: None,
                color: None,
            },
        };
        self.store
            .update(|configuration| configuration.set_selected(&key.controller, &[job], false))
            .map_err(SettingsError::Configuration)?;
        Ok(true)
    }

    pub fn attach_discovery(&mut self, worker: (DiscoveryWorker, Receiver<DiscoveryUpdate>)) {
        self.discovery = Some(worker);
        self.reload_projects();
    }
    pub fn projects(&self) -> &[DiscoveredJob] {
        &self.jobs
    }
    pub(super) fn reset_projects(&mut self) {
        if let Some((worker, _)) = &self.discovery {
            worker.cancel();
        }
        self.expected_discovery = None;
        self.loading = false;
        self.jobs.clear();
        self.discovery_error = None;
        self.project_search.clear();
        self.focus_project_search = false;
    }
    pub fn reload_projects(&mut self) {
        self.reset_projects();
        if let (Some(controller), Some((worker, _))) = (&self.original, &self.discovery) {
            let certificate = self
                .configuration()
                .controller_certificate(controller)
                .cloned();
            match worker.request_with_certificate(controller, certificate) {
                Ok(id) => {
                    self.expected_discovery = Some((id, controller.clone()));
                    self.loading = true;
                }
                Err(error) => self.discovery_error = Some(ProjectsError::Worker(error)),
            }
        }
    }
    pub fn cancel_projects(&mut self) {
        if let Some((worker, _)) = &self.discovery {
            worker.cancel();
        }
        self.expected_discovery = None;
        self.loading = false;
        self.discovery_error = Some(ProjectsError::Discovery(
            crate::jenkins::DiscoveryError::Cancelled,
        ));
    }
    pub fn poll_projects(&mut self) {
        if let Some((_, updates)) = &self.discovery {
            loop {
                match updates.try_recv() {
                    Ok(update) => {
                        if self.expected_discovery.as_ref()
                            == Some(&(update.id, update.controller.clone()))
                            && self.original.as_ref() == Some(&update.controller)
                        {
                            self.loading = false;
                            match update.result {
                                Ok(jobs) => {
                                    self.jobs = jobs;
                                    self.discovery_error = None;
                                }
                                Err(error) => self.discovery_error = Some(error),
                            }
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        if self.expected_discovery.take().is_some() {
                            self.loading = false;
                            self.discovery_error = Some(ProjectsError::Worker(WorkerError::Closed));
                        }
                        break;
                    }
                }
            }
        }
    }
    pub fn stop_discovery(&mut self) {
        if let Some((worker, _)) = &self.discovery {
            worker.stop();
        }
        self.expected_discovery = None;
        self.loading = false;
    }
    pub fn discovery_finished(&self) -> bool {
        self.discovery
            .as_ref()
            .is_none_or(|(worker, _)| worker.is_finished())
    }
    pub fn join_discovery(&mut self) -> Result<(), WorkerError> {
        match &mut self.discovery {
            Some((worker, _)) => worker.join(),
            None => Ok(()),
        }
    }
    pub fn select_projects(
        &mut self,
        jobs: &[DiscoveredJob],
        selected: bool,
    ) -> Result<bool, SettingsError> {
        let controller = self
            .original
            .as_ref()
            .ok_or(SettingsError::Configuration(ConfigError::UnknownServer))?;
        self.store
            .update(|configuration| configuration.set_selected(controller, jobs, selected))
            .map_err(SettingsError::Configuration)?;
        self.error = None;
        Ok(true)
    }
    pub fn clear_projects(&mut self) -> Result<bool, SettingsError> {
        let controller = self
            .original
            .as_ref()
            .ok_or(SettingsError::Configuration(ConfigError::UnknownServer))?;
        self.store
            .update(|configuration| configuration.clear_selected(controller))
            .map_err(SettingsError::Configuration)?;
        self.error = None;
        Ok(true)
    }
    pub(super) fn project_panel(&mut self, ui: &mut egui::Ui) -> bool {
        ui.separator();
        ui.heading("Projects");
        let Some(controller) = self.original.clone() else {
            ui.label("Save or select a server to choose projects.");
            return false;
        };
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.discovery.is_some(),
                    egui::Button::new("Reload projects"),
                )
                .clicked()
            {
                self.reload_projects();
            }
            if ui.button("Cancel discovery").clicked() {
                self.cancel_projects();
            }
        });
        if self.loading {
            ui.label("Loading projects…");
        }
        if let Some(error) = self.discovery_error {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        ui.horizontal(|ui| {
            let label = ui.label("Search projects");
            let search = ui
                .text_edit_singleline(&mut self.project_search)
                .labelled_by(label.id);
            if std::mem::take(&mut self.focus_project_search) {
                search.request_focus();
                search.scroll_to_me(Some(egui::Align::Center));
            }
        });
        let settings = &self.configuration().servers()[&controller];
        let mut jobs: BTreeMap<_, _> = self
            .jobs
            .iter()
            .map(|job| (job.job.url.clone(), (job.clone(), false)))
            .collect();
        for (relative, path) in &settings.selected {
            let url = format!("{controller}{relative}");
            jobs.entry(url.clone()).or_insert_with(|| {
                (
                    DiscoveredJob {
                        path: path.clone(),
                        job: JobEntry {
                            name: String::new(),
                            url,
                            class: None,
                            color: None,
                        },
                    },
                    true,
                )
            });
        }
        let query = self.project_search.to_lowercase();
        let visible: Vec<_> = jobs
            .into_values()
            .filter(|(job, _)| job.path.join(" / ").to_lowercase().contains(&query))
            .collect();
        let mut actions = Vec::new();
        let mut clear = false;
        ui.horizontal_wrapped(|ui| {
            for (label, selected) in [("Select visible", true), ("Deselect visible", false)] {
                if ui
                    .add_enabled(!visible.is_empty(), egui::Button::new(label))
                    .clicked()
                {
                    actions.push((
                        visible
                            .iter()
                            .map(|(job, _)| job.clone())
                            .collect::<Vec<_>>(),
                        selected,
                    ));
                }
            }
            if ui.button("Clear all choices").clicked() {
                clear = true;
            }
        });
        if visible.is_empty() {
            if !query.is_empty() {
                ui.label("No projects match your search.");
            } else if !self.loading && self.discovery_error.is_none() {
                ui.label("No projects found.");
            }
        }
        ui.scope(|ui| {
            for (job, unavailable) in &visible {
                ui.push_id(&job.job.url, |ui| {
                    let mut selected = settings
                        .selected
                        .contains_key(job.job.url.strip_prefix(&controller).unwrap_or(""));
                    if ui.checkbox(&mut selected, job.path.join(" / ")).changed() {
                        actions.push((vec![job.clone()], selected));
                    }
                    if *unavailable {
                        ui.label(
                            egui::RichText::new("Saved · unavailable in discovery")
                                .small()
                                .weak(),
                        );
                    }
                });
            }
        });
        let mut changed = false;
        for (jobs, selected) in actions {
            match self.select_projects(&jobs, selected) {
                Ok(saved) => changed |= saved,
                Err(error) => self.error = Some(error),
            }
        }
        if clear {
            match self.clear_projects() {
                Ok(saved) => changed |= saved,
                Err(error) => self.error = Some(error),
            }
        }
        changed
    }
}

#[cfg(test)]
#[path = "../../../tests/support/project_picker.rs"]
mod tests;
