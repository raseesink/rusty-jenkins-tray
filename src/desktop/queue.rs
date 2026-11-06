//! Confirmation of captured queued work, independent of running-build state.
use super::{Desktop, builds};
use eframe::egui;

impl Desktop {
    pub(super) fn queue_target(&self, key: &crate::polling::JobKey) -> Option<builds::QueueTarget> {
        if self.worker_failed {
            return None;
        }
        if !self
            .configuration
            .servers()
            .get(&key.controller)
            .is_some_and(|server| server.selected.contains_key(&key.relative_url))
        {
            return None;
        }
        builds::QueueTarget::observed(self.report.as_ref()?, key)
    }
    pub fn begin_cancel_queue(
        &mut self,
        key: &crate::polling::JobKey,
    ) -> Result<(), builds::BuildError> {
        if self.quitting {
            return Err(builds::BuildError::Stopped);
        }
        let builds = self.builds.as_ref().ok_or(builds::BuildError::Stopped)?;
        if !builds.can_submit() {
            return Err(builds::BuildError::Busy);
        }
        self.queue_confirmation = Some(
            self.queue_target(key)
                .ok_or(builds::BuildError::NotQueued)?,
        );
        self.abort_confirmation = None;
        Ok(())
    }
    pub fn confirm_cancel_queue(&mut self) -> Result<(), builds::BuildError> {
        if self.quitting {
            return Err(builds::BuildError::Stopped);
        }
        let target = self
            .queue_confirmation
            .take()
            .ok_or(builds::BuildError::NotQueued)?;
        if self.queue_target(target.key()).as_ref() != Some(&target) {
            return Err(builds::BuildError::NotQueued);
        }
        self.builds
            .as_mut()
            .ok_or(builds::BuildError::Stopped)?
            .request_cancel_queue(target, &self.configuration)
    }
    pub(super) fn show_queue_confirmation(&mut self, ctx: &egui::Context) {
        let Some(target) = self.queue_confirmation.clone() else {
            return;
        };
        let eligible = self.queue_target(target.key()).as_ref() == Some(&target);
        let ready = !self.quitting
            && self
                .builds
                .as_ref()
                .is_some_and(builds::BuildActions::can_submit);
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("Confirm queue cancellation")
            .open(&mut open).collapsible(false).resizable(false)
            .default_width(500.0).default_height(180.0)
            .max_height((ctx.content_rect().height()-48.0).max(200.0)).vscroll(true)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.heading(format!("Cancel queue item #{}?", target.id()));
                ui.label(format!("{}{}", target.key().controller, target.key().relative_url));
                ui.label("This asks Jenkins to cancel this queued item. It will not stop a running build.");
                if !eligible { ui.label(builds::BuildError::NotQueued.to_string()); }
                if !ready { ui.label("Build actions are unavailable or busy."); }
                confirm = ui.add_enabled(eligible && ready, egui::Button::new("Confirm cancellation")).clicked();
                cancel = ui.button("Keep queued").clicked();
            });
        if confirm {
            let _ = self.confirm_cancel_queue();
        }
        if cancel || !open {
            self.queue_confirmation = None;
        }
    }
}
