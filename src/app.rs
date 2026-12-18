//! The application: its state, loading/saving, and the per-frame `update`.
//! Each window lives in its own file in `src/app/`; reusable widgets are in `src/ui/`.

mod editor_windows;
mod settings_window;
mod stats_window;
mod tasks_window;
mod timer_view;

use std::path::Path;
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate};

use crate::settings::{ElementId, Settings, Styles};
use crate::stats::{monday_of, History, HISTORY_FILE};
use crate::tasks::{TaskList, TASK_FILE};
use crate::timer::{Phase, PhaseFinished, Timer, TimerState};

/// A named snapshot of the whole appearance (styles, positions, background).
#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct SavedLayout {
    pub name: String,
    pub styles: Styles,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct PomodoroApp {
    #[serde(skip)]
    show_settings: bool,
    settings: Settings,

    #[serde(skip)]
    show_tasks: bool,
    #[serde(skip)]
    tasks: TaskList,
    #[serde(skip)]
    new_task_title: String,
    #[serde(skip)]
    task_error: Option<String>,

    /// Statistics window open/closed (toggled from the menu bar).
    #[serde(skip)]
    show_stats: bool,
    /// Finished work blocks, kept in their own `history.json`.
    #[serde(skip)]
    history: History,
    /// Last problem with reading/writing `history.json`.
    #[serde(skip)]
    history_error: Option<String>,
    /// Monday of the week shown in the statistics window.
    #[serde(skip)]
    stats_week: NaiveDate,

    #[serde(skip)]
    timer: Timer,

    #[serde(skip)]
    customize: bool,

    styles: Styles,

    #[serde(skip)]
    editing: Option<ElementId>, // which element's edit window is open

    #[serde(skip)]
    editing_background: bool,

    /// Layouts saved by the user (kept between runs).
    saved_layouts: Vec<SavedLayout>,

    /// When customizing, dropped elements snap to a grid.
    snap_to_grid: bool,
    /// Grid spacing in points.
    grid_size: f32,

    /// Text typed into the "layout name" field.
    #[serde(skip)]
    new_layout_name: String,
}

impl Default for PomodoroApp {
    fn default() -> Self {
        Self {
            show_settings: true,
            settings: Settings::default(),

            show_tasks: false,
            tasks: TaskList::new(),
            new_task_title: String::new(),
            task_error: None,

            show_stats: false,
            history: History::new(),
            history_error: None,
            stats_week: monday_of(Local::now().date_naive()),

            timer: Timer::new(),
            styles: Styles::default(),
            editing: None,

            customize: false,
            editing_background: false,

            saved_layouts: Vec::new(),

            snap_to_grid: true,
            grid_size: 20.0,
            new_layout_name: String::new(),
        }
    }
}

impl PomodoroApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        // Load previous app state (if any).
        let mut app: Self = if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        };

        let (tasks, error) = TaskList::load_or_backup(Path::new(TASK_FILE));
        app.tasks = tasks;
        app.task_error = error;

        let (history, error) = History::load_or_backup(Path::new(HISTORY_FILE));
        app.history = history;
        app.history_error = error;

        app
    }

    fn save_tasks(&mut self) {
        self.task_error = self
            .tasks
            .save(Path::new(TASK_FILE))
            .err()
            .map(|e| format!("Could not save tasks: {e}"));
    }

    /// Writes the statistics history to `history.json`.
    fn save_history(&mut self) {
        self.history_error = self
            .history
            .save(Path::new(HISTORY_FILE))
            .err()
            .map(|e| format!("Could not save statistics: {e}"));
    }

    /// Replaces the whole appearance and moves the windows to the new positions.
    fn apply_styles(&mut self, ctx: &egui::Context, styles: Styles) {
        self.styles = styles;
        self.editing = None;
        self.editing_background = false;
        // egui remembers window positions during the session;
        // forget them so the windows jump to the new layout.
        ctx.memory_mut(|m| m.reset_areas());
    }

    /// Saves the current appearance under `name`; an existing layout with the same name is overwritten.
    fn save_layout(&mut self, name: String) {
        let layout = SavedLayout { name, styles: self.styles.clone() };

        if let Some(existing) = self.saved_layouts.iter_mut().find(|l| l.name == layout.name) {
            *existing = layout;
        } else {
            self.saved_layouts.push(layout);
        }
    }

    fn on_phase_finished(&mut self, ctx: &egui::Context, event: PhaseFinished) {
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
            egui::UserAttentionType::Informational,
        ));

        // Only finished (not skipped) work blocks count as productive time.
        if event.finished == Phase::Work {
            self.history.add(Local::now(), event.duration);
            self.save_history();
        }
    }
}

impl eframe::App for PomodoroApp {
    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();

        if let Some(event) = self.timer.tick(now, &self.settings) {
            self.on_phase_finished(ctx, event);
        }

        if matches!(self.timer.state, TimerState::Running { .. }) {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                if ui.button("Quit").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }

                ui.add_space(16.0);

                if ui.button("Settings").clicked() {
                    self.show_settings = !self.show_settings;
                }

                ui.add_space(16.0);

                if ui.button("Tasks").clicked() {
                    self.show_tasks = !self.show_tasks;
                }

                ui.add_space(16.0);

                if ui.button("Stats").clicked() {
                    self.show_stats = !self.show_stats;
                }
            });
        });

        // Floating windows (drawn above the timer elements).
        self.tasks_window(ctx);
        self.stats_window(ctx);
        self.settings_window(ctx);

        // The timer itself, then the edit windows on top of it.
        self.timer_view(ctx, now);
        self.editor_windows(ctx);
    }
}
