//! Dense monitor rows, with fixed heights for viewport rendering.
use super::{
    Desktop, controller_disclosure, details, job_actions,
    monitor::{self, Group, Job, Matches},
    names, navigation,
    order::BuildDate,
    presentation, project_picker_button, status_color, typography,
};
use crate::{
    BuildStatus,
    polling::{JobKey, JobView},
    tray,
};
use eframe::egui::{self, Rect, RichText, accesskit::SortDirection};
use std::{cmp::Reverse, collections::BTreeSet};

const ROW_HEIGHT: f32 = 52.0;
const COLUMNS: [Column; 5] = [
    Column::Job,
    Column::Status,
    Column::Date(BuildDate::Build),
    Column::Date(BuildDate::Success),
    Column::Date(BuildDate::Failure),
];

#[derive(Clone, Copy, Eq, PartialEq)]
enum Column {
    Job,
    Status,
    Date(BuildDate),
}

impl Column {
    fn label(self) -> &'static str {
        match self {
            Self::Job => "Job",
            Self::Status => "Status",
            Self::Date(date) => date.label(),
        }
    }
}

#[derive(Clone, Copy)]
struct Sort {
    column: Column,
    descending: bool,
}

impl Sort {
    fn jobs(self, jobs: &mut [Job<'_>], friendly_names: bool, current: bool) {
        match self.column {
            Column::Job if self.descending => jobs.sort_by_cached_key(|(_, view)| {
                Reverse(title(view, friendly_names).to_lowercase())
            }),
            Column::Job => {
                jobs.sort_by_cached_key(|(_, view)| title(view, friendly_names).to_lowercase())
            }
            Column::Status => {
                if self.descending {
                    jobs.sort_by_key(|(_, view)| Reverse(status_order(view, current)));
                } else {
                    jobs.sort_by_key(|(_, view)| status_order(view, current));
                }
            }
            // Reverse the dates, keeping missing dates below all present dates.
            Column::Date(date) if self.descending => {
                jobs.sort_by_cached_key(|(_, view)| Reverse(date.observed(view)));
            }
            Column::Date(field) => {
                jobs.sort_by_cached_key(|(_, view)| {
                    let date = field.observed(view);
                    (date.is_none(), date)
                });
            }
        }
    }
}

fn status_order(view: &JobView, current: bool) -> impl Ord {
    let status = monitor::row_status(view, current);
    (
        status.result,
        status.building,
        status.stuck,
        view.error.is_some(),
    )
}

fn title(view: &JobView, friendly_names: bool) -> String {
    if friendly_names && let Some(alias) = names::friendly_title(view) {
        alias
    } else {
        view.path.join(" / ")
    }
}

#[derive(Default)]
pub(super) struct Table {
    all_controllers: bool,
    sort: Option<Sort>,
    focused: Option<FocusedRow>,
    menu_position: Option<(JobKey, usize)>,
    detail: Option<JobKey>,
    restore_focus: Option<JobKey>,
    focus_details: bool,
}

struct FocusedRow {
    key: JobKey,
    id: egui::Id,
    index: usize,
}

enum Row<'a> {
    Controller(&'a Group<'a>),
    Job(Job<'a>),
}

impl Row<'_> {
    fn matches(&self, key: &JobKey) -> bool {
        matches!(self, Self::Job((candidate, _)) if *candidate == key)
    }
}

pub(super) struct Interaction<'a> {
    pub collapsed: &'a mut BTreeSet<String>,
    pub menu: Option<&'a mut job_actions::Menu>,
    pub jobs: &'a mut job_actions::Requests,
    pub project_picker: &'a mut Option<String>,
}

#[derive(Clone, Copy)]
pub(super) struct Columns([f32; 5]);

impl Columns {
    fn new(total: f32) -> Self {
        let date = (total * 0.175).clamp(92.0, 155.0);
        let status = (total * 0.23).clamp(118.0, 185.0);
        let job = (total - status - 3.0 * date).max(0.0);
        Self([job, status, date, date, date])
    }

    fn rect(self, left: f32, top: f32, column: usize, height: f32) -> Rect {
        let left = left + self.0[..column].iter().sum::<f32>();
        Rect::from_min_size(egui::pos2(left, top), egui::vec2(self.0[column], height))
    }
}

impl Table {
    pub fn leave(&mut self) {
        self.focused = None;
        self.menu_position = None;
        self.detail = None;
        self.restore_focus = None;
        self.focus_details = false;
    }

    pub fn retain_jobs(&mut self, report: &crate::polling::PollReport) {
        self.focused = self
            .focused
            .take()
            .filter(|row| report.jobs.contains_key(&row.key));
        self.detail = self
            .detail
            .take()
            .filter(|key| report.jobs.contains_key(key));
    }

    pub fn scope_selector(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_label("Controllers")
            .selected_text(if self.all_controllers {
                "All controllers"
            } else {
                "By controller"
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.all_controllers, false, "By controller");
                ui.selectable_value(&mut self.all_controllers, true, "All controllers");
            });
    }

    pub fn header(&mut self, ui: &mut egui::Ui) -> Columns {
        // Leave the same space beside the fixed header and the scrolling body.
        let width = (ui.available_width() - 16.0).max(0.0);
        let columns = Columns::new(width);
        let (header, _) = ui.allocate_exact_size(egui::vec2(width, 31.0), egui::Sense::hover());
        for (index, column) in COLUMNS.into_iter().enumerate() {
            let selected = self.sort.filter(|sort| sort.column == column);
            let arrow = match selected {
                Some(Sort {
                    descending: true, ..
                }) => " ↓",
                Some(_) => " ↑",
                None => "",
            };
            let rect = columns
                .rect(header.left(), header.top(), index, header.height())
                .shrink2(egui::vec2(2.0, 0.0));
            let mut cell = cell(ui, rect, egui::Id::unique(("table-header", index)));
            cell.spacing_mut().button_padding.x = 2.0;
            let response = cell.add_sized(
                rect.size(),
                egui::Button::new(format!("{}{arrow}", column.label())),
            );
            cell.ctx().accesskit_node_builder(response.id, |node| {
                node.set_label(column.label());
                if let Some(sort) = selected {
                    let (direction, description) = if sort.descending {
                        (SortDirection::Descending, "Sorted descending")
                    } else {
                        (SortDirection::Ascending, "Sorted ascending")
                    };
                    node.set_sort_direction(direction);
                    node.set_description(description);
                } else {
                    node.set_description("Sort by this column");
                }
            });
            if response.clicked() {
                let descending =
                    selected.map_or(matches!(column, Column::Date(_)), |sort| !sort.descending);
                self.sort = Some(Sort { column, descending });
                ui.request_repaint();
            }
        }
        columns
    }

    pub fn rows(
        &mut self,
        ui: &mut egui::Ui,
        viewport: Rect,
        columns: Columns,
        desktop: &Desktop,
        matches: &Matches<'_>,
        mut interaction: Interaction<'_>,
    ) {
        let current = matches.current;
        let friendly = desktop.configuration.show_project_display_names();
        let mut rows = Vec::with_capacity(matches.count + matches.groups.len());
        if self.all_controllers {
            let mut jobs: Vec<_> = matches
                .groups
                .iter()
                .flat_map(|group| group.jobs.iter().copied())
                .collect();
            if let Some(sort) = self.sort {
                sort.jobs(&mut jobs, friendly, current);
            }
            rows.extend(jobs.into_iter().map(Row::Job));
        } else {
            for group in &matches.groups {
                rows.push(Row::Controller(group));
                if matches.filtered() || !interaction.collapsed.contains(group.controller) {
                    if let Some(sort) = self.sort {
                        let mut jobs = group.jobs.clone();
                        sort.jobs(&mut jobs, friendly, current);
                        rows.extend(jobs.into_iter().map(Row::Job));
                    } else {
                        rows.extend(group.jobs.iter().copied().map(Row::Job));
                    }
                }
            }
        }

        let focused = self
            .focused
            .take()
            .filter(|row| ui.memory(|memory| memory.focused() == Some(row.id)));
        let focused = focused.and_then(|owner| {
            rows.iter()
                .position(|row| row.matches(&owner.key))
                .map(|index| (owner, index))
        });
        let restored = self
            .restore_focus
            .take()
            .and_then(|key| rows.iter().position(|row| row.matches(&key)));
        let next_focus = restored.or_else(|| {
            focused.as_ref().and_then(|(owner, index)| {
                let navigate = interaction
                    .menu
                    .as_ref()
                    .is_some_and(|menu| !menu.is_open())
                    && self.detail.is_none();
                if navigate && let Some(next) = navigation_target(ui, &rows, *index) {
                    Some(next)
                } else if *index != owner.index {
                    Some(*index)
                } else {
                    None
                }
            })
        });
        let mut previous_menu_position = self.menu_position.take();
        let menu_row = interaction
            .menu
            .as_ref()
            .and_then(|menu| menu.owner())
            .and_then(|owner| {
                rows.iter().position(|row| row.matches(owner)).map(|index| {
                    let moved = previous_menu_position
                        .as_ref()
                        .is_some_and(|(key, prev)| key == owner && *prev != index);
                    (index, moved)
                })
            });
        let origin = ui.next_widget_position();
        let row_width = columns.0.iter().sum();
        let total_height = ROW_HEIGHT * rows.len() as f32;
        let content = Rect::from_min_size(origin, egui::vec2(row_width, total_height));
        ui.advance_cursor_after_rect(content);
        let first = ((viewport.top() / ROW_HEIGHT).floor() as usize).saturating_sub(1);
        let last = ((viewport.bottom() / ROW_HEIGHT).ceil() as usize + 1).min(rows.len());
        let mut indices: Vec<_> = (first.min(last)..last).collect();
        if let Some(index) = next_focus.or(focused.as_ref().map(|(_, index)| *index)) {
            indices.push(index);
        }
        if let Some((index, true)) = menu_row {
            indices.push(index);
        }
        indices.sort_unstable();
        indices.dedup();

        for index in indices {
            let rect = Rect::from_min_size(
                content.left_top() + egui::vec2(0.0, index as f32 * ROW_HEIGHT),
                egui::vec2(row_width, ROW_HEIGHT),
            );
            match rows[index] {
                Row::Controller(group) => controller_row(
                    ui,
                    rect,
                    desktop,
                    group,
                    matches.filtered(),
                    &mut interaction,
                ),
                Row::Job(job) => {
                    let (key, view) = job;
                    if index % 2 == 0 {
                        ui.painter()
                            .rect_filled(rect, 4, ui.visuals().faint_bg_color);
                    }
                    let status = monitor::row_status(view, current);
                    let response = self.job_title(
                        ui,
                        columns.rect(rect.left(), rect.top(), 0, ROW_HEIGHT),
                        job,
                        desktop,
                    );
                    if response.double_clicked() {
                        if let Some(destinations) = navigation::Destinations::for_job(key, view) {
                            interaction.jobs.push((
                                key.clone(),
                                job_actions::Command::Open(destinations.default),
                            ));
                        }
                    } else if response.clicked() && self.detail.as_ref() != Some(key) {
                        self.detail = Some(key.clone());
                        self.focus_details = true;
                    }
                    if next_focus == Some(index) {
                        response.request_focus();
                        ui.scroll_to_rect_animation(
                            rect,
                            None,
                            egui::style::ScrollAnimation::none(),
                        );
                    } else if response.gained_focus() {
                        ui.scroll_to_rect(rect, None);
                    }
                    if response.has_focus() || next_focus == Some(index) {
                        self.focused = Some(FocusedRow {
                            key: key.clone(),
                            id: response.id,
                            index,
                        });
                        ui.memory_mut(|memory| {
                            memory.set_focus_lock_filter(
                                response.id,
                                egui::EventFilter {
                                    vertical_arrows: true,
                                    ..Default::default()
                                },
                            )
                        });
                    }
                    if let Some(menu) = &mut interaction.menu {
                        if ui.is_rect_visible(response.rect) {
                            let destinations = navigation::Destinations::for_job(key, view);
                            let controls = job_actions::Controls {
                                desktop,
                                key,
                                destinations: destinations.as_ref(),
                            };
                            menu.show(&response, &controls, interaction.jobs);
                            if menu.owner() == Some(key) {
                                self.menu_position = Some((key.clone(), index));
                            }
                        } else if menu_row == Some((index, true)) {
                            // Reopen at the new anchor after the scroll area reveals it.
                            ui.scroll_to_rect_animation(
                                rect,
                                Some(egui::Align::Center),
                                egui::style::ScrollAnimation::none(),
                            );
                            menu.keep_open_for_frame();
                            self.menu_position = previous_menu_position.take();
                            ui.request_repaint();
                        }
                    }

                    let mut status_cell = row_cell(ui, columns, rect, key, 1);
                    show_status(
                        &mut status_cell,
                        status,
                        !current || view.error.is_some(),
                        desktop.dark,
                    );
                    for (index, field) in BuildDate::COLUMNS.into_iter().enumerate() {
                        let mut date = row_cell(ui, columns, rect, key, index + 2);
                        date.add(
                            egui::Label::new(
                                RichText::new(date_label(field.observed(view))).small(),
                            )
                            .selectable(false),
                        );
                    }
                }
            }
        }
    }

    fn job_title(
        &self,
        ui: &mut egui::Ui,
        rect: Rect,
        (key, view): Job<'_>,
        desktop: &Desktop,
    ) -> egui::Response {
        let mut cell = cell(
            ui,
            rect.shrink2(egui::vec2(3.0, 2.0)),
            egui::Id::unique(("table-job", key)),
        );
        let name = title(view, desktop.configuration.show_project_display_names());
        cell.spacing_mut().button_padding = egui::vec2(3.0, 0.0);
        let response = cell.add(
            egui::Button::new(typography::heading(&cell, &name, 16.0))
                .min_size(egui::vec2(cell.available_width(), 22.0))
                .truncate()
                .frame_when_inactive(false)
                .selected(self.detail.as_ref() == Some(key)),
        ).on_hover_text(format!("{name}\n{}{}\nEnter for details. Double-click to open Jenkins. Right-click or Shift+F10 for actions. Up and Down move between jobs.", key.controller, key.relative_url));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_label(&name);
            node.set_description(&key.controller);
        });
        if self.all_controllers {
            cell.add(
                egui::Label::new(RichText::new(&key.controller).small().weak())
                    .truncate()
                    .selectable(false),
            )
            .on_hover_text(&key.controller);
        }
        response
    }

    pub fn show_details(
        &mut self,
        ctx: &egui::Context,
        desktop: &Desktop,
        requests: &mut job_actions::Requests,
    ) {
        let Some(key) = &self.detail else {
            return;
        };
        let Some((report, view)) = desktop
            .report
            .as_ref()
            .and_then(|report| report.jobs.get(key).map(|view| (report, view)))
        else {
            self.detail = None;
            return;
        };
        let destinations = navigation::Destinations::for_job(key, view);
        let detail = details::JobDetails::from_view(view);
        let controls = job_actions::Controls {
            desktop,
            key,
            destinations: destinations.as_ref(),
        };
        let mut open = true;
        let mut close = false;
        let focus_details = std::mem::take(&mut self.focus_details);
        let current = !desktop.worker_failed && !report.cancelled;
        egui::Window::new("Job details")
            .id(egui::Id::unique(("table-job-details", key)))
            .open(&mut open)
            .collapsible(false)
            .default_width(490.0)
            .max_height((ctx.content_rect().height() - 100.0).max(180.0))
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let close_button = ui.button("Close job details");
                    if focus_details {
                        close_button.request_focus();
                    }
                    close = close_button.clicked();
                    ui.heading(title(
                        view,
                        desktop.configuration.show_project_display_names(),
                    ));
                });
                ui.label(RichText::new(&key.controller).small().weak());
                presentation::status_badge(ui, monitor::row_status(view, current), desktop.dark);
                if let Some(error) = view.error {
                    ui.label(format!("Stale · {error:?}"));
                } else if !current {
                    ui.label("Stale");
                }
                if current && let Some(queue) = details::queue_status(view) {
                    ui.label(queue);
                }
                controls.inline(ui, view, &detail, true, true, requests);
            });
        if close || !open {
            self.restore_focus = self.detail.take();
            ctx.request_repaint();
        }
    }
}

fn cell(ui: &mut egui::Ui, rect: Rect, id: egui::Id) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .scope_id(id)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(rect));
    child.spacing_mut().item_spacing.y = 0.0;
    child
}

fn row_cell(
    ui: &mut egui::Ui,
    columns: Columns,
    row: Rect,
    key: &JobKey,
    column: usize,
) -> egui::Ui {
    let rect = columns
        .rect(row.left(), row.top(), column, ROW_HEIGHT)
        .shrink2(egui::vec2(4.0, 1.0));
    cell(ui, rect, egui::Id::unique(("table-cell", key, column)))
}

fn controller_row(
    ui: &mut egui::Ui,
    rect: Rect,
    desktop: &Desktop,
    group: &Group<'_>,
    filtered: bool,
    interaction: &mut Interaction<'_>,
) {
    ui.painter().rect_filled(
        rect.shrink2(egui::vec2(0.0, 1.0)),
        4,
        ui.visuals().widgets.inactive.bg_fill,
    );
    let name = &group.settings.display_name;
    let controller = group.controller;
    let rect = rect.shrink2(egui::vec2(5.0, 1.0));
    let picker_width = 140.0;
    let name_rect = Rect::from_min_max(
        rect.min,
        rect.right_bottom() - egui::vec2(picker_width, 0.0),
    );
    let mut name_ui = cell(
        ui,
        name_rect,
        egui::Id::unique(("table-controller", controller)),
    );
    if filtered {
        name_ui.add(egui::Label::new(typography::heading(&name_ui, name, 18.0)).truncate());
    } else {
        controller_disclosure(&mut name_ui, interaction.collapsed, controller, name, true);
    }
    name_ui
        .add(
            egui::Label::new(RichText::new(controller).small().weak())
                .truncate()
                .selectable(false),
        )
        .on_hover_text(controller);
    let picker_rect = Rect::from_min_max(egui::pos2(name_rect.right(), rect.top()), rect.max);
    let mut picker_ui = cell(
        ui,
        picker_rect,
        egui::Id::unique(("table-project-picker", controller)),
    );
    let available = !desktop.quitting
        && desktop
            .settings
            .as_ref()
            .is_some_and(|settings| settings.can_open_project_picker(controller));
    if project_picker_button(
        &mut picker_ui,
        available,
        "Manage projects",
        name,
        controller,
    ) {
        *interaction.project_picker = Some(controller.to_owned());
    }
}

fn show_status(ui: &mut egui::Ui, status: BuildStatus, stale: bool, dark: bool) {
    ui.colored_label(
        status_color(status.result, dark),
        tray::result_label(status.result),
    );
    let activity = match (status.building, status.stuck, stale) {
        (true, _, true) => Some("Building · Stale"),
        (false, _, true) => Some("Stale"),
        (true, true, false) => Some("Building · Stuck"),
        (true, false, false) => Some("Building"),
        (false, true, false) => Some("Stuck"),
        (false, false, false) => None,
    };
    if let Some(activity) = activity {
        ui.label(RichText::new(activity).small());
    }
}

fn date_label(date: Option<time::UtcDateTime>) -> String {
    date.map_or_else(
        || "—".into(),
        |date| {
            let utc = details::format_utc(date);
            let (day, time) = utc
                .split_once(' ')
                .expect("UTC format includes date and time");
            format!("{day}\n{time}")
        },
    )
}

fn navigation_target(ui: &egui::Ui, rows: &[Row<'_>], index: usize) -> Option<usize> {
    ui.input_mut(|input| {
        let job = |&index: &usize| matches!(rows[index], Row::Job(_));
        if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
            (index + 1..rows.len()).find(job)
        } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
            (0..index).rfind(job)
        } else {
            None
        }
    })
}
