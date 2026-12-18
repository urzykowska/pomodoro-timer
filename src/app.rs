use std::time::{Duration, Instant};
use std::path::Path;

use crate::settings::{ElementId, Settings, Styles};
use crate::style::{BackgroundStyle, ElementStyle, FontChoice};
use crate::timer::{Phase, Timer, TimerState, PhaseFinished};
use crate::stats::{format_hm, monday_of, History, WeekStats, HISTORY_FILE};
use crate::tasks::{TaskList, TASK_FILE};

use chrono::{Datelike, Days, Local, NaiveDate};

/// A named snapshot of the whole appearance (styles, positions, background).
#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct SavedLayout {
    pub name: String,
    pub styles: Styles,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct TemplateApp {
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

impl Default for TemplateApp {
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

impl TemplateApp {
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

impl eframe::App for TemplateApp {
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

        if self.show_tasks {
            let mut open = true;
            let start = ctx.available_rect().left_top() + egui::vec2(10.0, 10.0);
            egui::Window::new("Tasks")
                .open(&mut open)
                .order(egui::Order::Foreground) // always above the elements
                .pivot(egui::Align2::LEFT_TOP)
                .default_pos(start)
                .movable(true)
                .collapsible(false)
                .resizable(false)
                .default_width(280.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let field = ui.add(
                            egui::TextEdit::singleline(&mut self.new_task_title).hint_text("New task").desired_width(190.0),
                        );
                        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let add = ui
                            .add_enabled(!self.new_task_title.trim().is_empty(), egui::Button::new("Add"))
                            .clicked();

                        if enter || add {
                            if self.tasks.add(&self.new_task_title).is_some() {
                                self.new_task_title.clear();
                                self.save_tasks();
                            }
                            field.request_focus();
                        }
                    });

                    ui.label(format!(
                        "{} to do, {} done",
                        self.tasks.active_count(), self.tasks.done_count()
                    ));
                    ui.separator();

                    let mut to_toggle = None;
                    let mut to_delete = None;

                    egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                        if self.tasks.is_empty() {
                            ui.weak("No tasks yet");
                        }

                        for task in self.tasks.tasks() {
                            ui.horizontal(|ui| {
                                let mut done = task.done;
                                let title= if task.done {
                                    egui::RichText::new(&task.title).strikethrough().weak()
                                } else {
                                    egui::RichText::new(&task.title)
                                };

                                if ui.checkbox(&mut done, title).changed() {
                                    to_toggle = Some(task.id);
                                }

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui|
                                {
                                    if ui.small_button("X").on_hover_text("Delete").clicked() {
                                        to_delete = Some(task.id);
                                    }
                                });
                            });
                        }
                    });

                    if let Some(id) = to_toggle {
                        self.tasks.toggle_done(id);
                        self.save_tasks();
                    }
                    if let Some(id) = to_delete{ 
                        self.tasks.remove(id);
                        self.save_tasks();
                    }

                    if self.tasks.done_count() > 0 {
                        ui.separator();
                        if ui.button("Clear done").clicked() {
                            self.tasks.clear_done();
                            self.save_tasks();
                        }
                    }

                    if let Some(error) = &self.task_error {
                        ui.separator();
                        ui.colored_label(egui::Color32::LIGHT_RED, error);
                    }
                });
            
            if !open {
                self.show_tasks = false;
            }
        }

        // Statistics: weekly productive time, same style as Tasks/Settings.
        if self.show_stats {
            let mut open = true;
            let start = ctx.available_rect().center_top() + egui::vec2(0.0, 10.0);

            egui::Window::new("Statistics")
                .open(&mut open)
                .order(egui::Order::Foreground)
                .pivot(egui::Align2::CENTER_TOP)
                .default_pos(start)
                .movable(true)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let today = Local::now().date_naive();
                    let this_week = monday_of(today);
                    let week = self.history.week_stats(self.stats_week, today);
                    let sunday = week.monday + Days::new(6);

                    // Week navigation.
                    ui.horizontal(|ui| {
                        if ui.button("<").on_hover_text("Previous week").clicked() {
                            self.stats_week = self.stats_week - Days::new(7);
                        }
                        ui.label(format!(
                            "Week {}: {} – {}",
                            week.monday.iso_week().week(),
                            week.monday.format("%d.%m"),
                            sunday.format("%d.%m.%Y"),
                        ));
                        let is_current = self.stats_week >= this_week;
                        if ui
                            .add_enabled(!is_current, egui::Button::new(">"))
                            .on_hover_text("Next week")
                            .clicked()
                        {
                            self.stats_week = self.stats_week + Days::new(7);
                        }
                        if !is_current && ui.button("This week").clicked() {
                            self.stats_week = this_week;
                        }
                    });

                    ui.separator();
                    week_chart(ui, &week, today);
                    ui.separator();

                    egui::Grid::new("stats_summary").num_columns(2).show(ui, |ui| {
                        ui.label("Total");
                        ui.strong(format_hm(week.total));
                        ui.end_row();

                        ui.label("Daily average");
                        ui.strong(format_hm(week.daily_average));
                        ui.end_row();

                        ui.label("Work blocks");
                        ui.strong(week.sessions.to_string());
                        ui.end_row();
                    });

                    if week.days_counted > 0 && week.days_counted < 7 {
                        ui.weak(format!("Average over the {} days so far.", week.days_counted));
                    }

                    if let Some(error) = &self.history_error {
                        ui.separator();
                        ui.colored_label(egui::Color32::LIGHT_RED, error);
                    }
                });

            if !open {
                self.show_stats = false;
            }
        }

        // Settings: a floating window drawn on top of the timer elements.
        // A local copy of the flag is used because the window's close button
        // needs `&mut bool` while the contents need `&mut self`.
        if self.show_settings {
            let mut open = true;

            // Initial place: top-right corner, just below the menu bar.
            // After that the user can drag the window anywhere.
            let start = ctx.available_rect().right_top() + egui::vec2(-10.0, 10.0);

            egui::Window::new("Settings")
                .open(&mut open)
                .order(egui::Order::Foreground) // always above the elements
                .pivot(egui::Align2::RIGHT_TOP)
                .default_pos(start)
                .movable(true)
                .collapsible(false)
                .resizable(false)
                .default_width(260.0)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label("Work");
                        ui.add(egui::Slider::new(&mut self.settings.work_min, 1..=120));
                        ui.label("Short break");
                        ui.add(egui::Slider::new(&mut self.settings.short_break_min, 1..=120));
                        ui.label("Long break");
                        ui.add(egui::Slider::new(&mut self.settings.long_break_min, 1..=120));
                        ui.label("Blocks before long break");
                        ui.add(egui::Slider::new(&mut self.settings.blocks_before_long, 1..=20));
                        ui.checkbox(&mut self.settings.auto_start_next, "Start next phase automatically");

                        ui.separator();

                        ui.checkbox(&mut self.customize, "customize");

                        // Grid options only matter while customizing.
                        ui.add_enabled_ui(self.customize, |ui| {
                            ui.checkbox(&mut self.snap_to_grid, "Snap to grid");
                            ui.add_enabled_ui(self.snap_to_grid, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Grid size");
                                    ui.add(egui::DragValue::new(&mut self.grid_size).range(5.0..=100.0).speed(1.0));
                                });
                            });
                        });

                        // Restore every appearance option (styles, layout, background) to defaults.
                        if ui.button("Default").clicked() {
                            self.apply_styles(ctx, Styles::default());
                        }

                        ui.separator();
                        ui.label("Layouts");

                        // Save the current appearance under a name.
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.new_layout_name)
                                    .hint_text("Name")
                                    .desired_width(120.0),
                            );

                            let name = self.new_layout_name.trim().to_owned();
                            if ui.add_enabled(!name.is_empty(), egui::Button::new("Save")).clicked() {
                                self.save_layout(name);
                                self.new_layout_name.clear();
                            }
                        });

                        // List of saved layouts. The vector can't be changed while we
                        // iterate over it, so remember the click and act after the loop.
                        let mut to_load = None;
                        let mut to_delete = None;

                        for (i, layout) in self.saved_layouts.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(&layout.name);
                                if ui.button("Load").clicked() {
                                    to_load = Some(i);
                                }
                                if ui.button("Delete").clicked() {
                                    to_delete = Some(i);
                                }
                            });
                        }

                        if let Some(i) = to_load {
                            let styles = self.saved_layouts[i].styles.clone();
                            self.apply_styles(ctx, styles);
                        }
                        if let Some(i) = to_delete {
                            self.saved_layouts.remove(i);
                        }
                    });
                });

            if !open {
                self.show_settings = false;
            }
        }

        let panel_fill = match &self.styles.app_background {
            BackgroundStyle::Color(color) => *color,
            BackgroundStyle::Image { .. } => ctx.style().visuals.panel_fill,
        };
        let panel_frame = egui::Frame::central_panel(&ctx.style()).fill(panel_fill);

        egui::CentralPanel::default().frame(panel_frame).show(ctx, |ui| {
            let panel_rect = ui.clip_rect();
            
            if let BackgroundStyle::Image { path } = &self.styles.app_background {
                if !path.is_empty() {
                    egui::Image::new(format!("file://{path}")).paint_at(ui, panel_rect);
                }
            }

            // Grid used while customizing (None = snapping off).
            let snap = (self.customize && self.snap_to_grid).then_some(self.grid_size);
            if let Some(grid) = snap {
                draw_grid(ui, panel_rect, grid);
            }

            if self.customize {
                let bg= ui.interact(panel_rect, ui.id().with("app_background"), egui::Sense::click());
                if bg.double_clicked() {
                    self.editing_background = true;
                }
            }

            let phase_name = match self.timer.phase {
                Phase::Work => "Work",
                Phase::ShortBreak => "Short break",
                Phase::LongBreak => "Long break",
            };

            let remaining = self.timer.remaining(now, &self.settings);

            if scaled_element(ctx, panel_rect, ElementId::Phase, self.customize, snap, true, &mut self.styles.phase, |ui, s| {
                ui.label(styled_text(phase_name, s));
            }) {
                self.editing = Some(ElementId::Phase);
            }

            if scaled_element(ctx, panel_rect, ElementId::Timer, self.customize, snap, true, &mut self.styles.timer, |ui, s| {
                ui.label(styled_text(format_mm_ss(remaining), s));
            }) {
                self.editing = Some(ElementId::Timer);
            }

            if scaled_element(ctx, panel_rect, ElementId::Blocks, self.customize, snap, true, &mut self.styles.blocks, |ui, s| {
                ui.label(styled_text(
                    format!("Blocks finished: {}", self.timer.completed_work_blocks),
                    s,
                ));
            }) {
                self.editing = Some(ElementId::Blocks);
            }

            // Buttons:
            if scaled_element(ctx, panel_rect, ElementId::MainButton, self.customize, snap, true, &mut self.styles.main_button, |ui, s| {
                match self.timer.state {
                    TimerState::Idle => {
                        if ui.button(styled_text("Start", s)).clicked() {
                            self.timer.start(now, &self.settings);
                        }
                    }
                    TimerState::Running { .. } => {
                        if ui.button(styled_text("Pause", s)).clicked() {
                            self.timer.pause(now);
                        }
                    }
                    TimerState::Paused { .. } => {
                        if ui.button(styled_text("Resume", s)).clicked() {
                            self.timer.resume(now);
                        }
                    }
                }
            }) {
                self.editing = Some(ElementId::MainButton);
            }

            // Button 2: Reset
            if scaled_element(ctx, panel_rect, ElementId::ResetButton, self.customize, snap, true, &mut self.styles.reset_button, |ui, s| {
                if ui.button(styled_text("Reset", s)).clicked() {
                    self.timer.reset();
                }
            }) {
                self.editing = Some(ElementId::ResetButton);
            }

            // Button 3: Skip
            if scaled_element(ctx, panel_rect, ElementId::SkipButton, self.customize, snap, true, &mut self.styles.skip_button, |ui, s| {
                if ui.button(styled_text("Skip", s)).clicked() {
                    self.timer.skip(now, &self.settings);
                }
            }) {
                self.editing = Some(ElementId::SkipButton);
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                egui::warn_if_debug_build(ui);
            });
        });

        // Editor for the app background (opened by double-clicking empty space).
        if self.editing_background {
            let mut open = true;

            egui::Window::new("Edit: Background")
                .open(&mut open)
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    background_editor(ui, &mut self.styles.app_background);
                });

            if !open || !self.customize {
                self.editing_background = false;
            }
        }

        if let Some(id) = self.editing {
            let mut open = true;

            egui::Window::new(format!("Edit: {}", id.title()))
                .open(&mut open)
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let style = self.styles.get_mut(id);

                    egui::ComboBox::from_label("Font")
                        .selected_text(style.font.name())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut style.font, FontChoice::Proportional, "Proportional");
                            ui.selectable_value(&mut style.font, FontChoice::Monospace, "Monospace");
                        });

                    ui.horizontal(|ui| {
                        ui.label("Font size");
                        ui.add(egui::DragValue::new(&mut style.font_size).range(8.0..=400.0).speed(0.5));
                    });

                    ui.horizontal(|ui| {
                        ui.label("Text colour");
                        ui.color_edit_button_srgba(&mut style.text_color);
                    });

                    ui.horizontal(|ui| {
                        ui.label("Background");
                        // The colour picker only makes sense for a colour background.
                        match &mut style.background {
                            BackgroundStyle::Color(color) => {
                                ui.color_edit_button_srgba(color);
                            }
                            BackgroundStyle::Image { path } => {
                                ui.label(format!("image: {path}"));
                            }
                        }
                    });

                    margin_editor(ui, "Margin", &mut style.margin);
                    margin_editor(ui, "Padding", &mut style.padding);

                    ui.separator();

                    ui.checkbox(&mut style.border_visibility, "Border");

                    // Colour and thickness only matter when the border is visible.
                    ui.add_enabled_ui(style.border_visibility, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Border colour");
                            ui.color_edit_button_srgba(&mut style.border_color);
                        });

                        ui.horizontal(|ui| {
                            ui.label("Border thickness");
                            ui.add(
                                egui::DragValue::new(&mut style.border_thickness)
                                    .range(0.0..=20.0)
                                    .speed(0.1),
                            );
                        });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Corner radius");
                        ui.add(egui::DragValue::new(&mut style.corner_radius).range(0..=50));
                    });

                });

            if !open || !self.customize {
                self.editing = None;
            }
        }

    }
}

fn format_mm_ss(d: std::time::Duration) -> String {
    let total_secs = (d.as_millis() + 999) / 1000;
    let minutes = total_secs / 60;
    let seconds = total_secs % 60;
    format!("{:02}:{:02}", minutes, seconds)
}

/// Colour used to fill the element's frame.
/// Image backgrounds are not drawn yet, so they fall back to transparent.
fn background_color(background: &BackgroundStyle) -> egui::Color32 {
    match background {
        BackgroundStyle::Color(color) => *color,
        BackgroundStyle::Image { .. } => egui::Color32::TRANSPARENT,
    }
}

/// Builds the element's frame from its style:
/// background, margin, padding, border and corner radius.
fn element_frame(style: &ElementStyle) -> egui::Frame {
    let stroke = if style.border_visibility {
        egui::Stroke::new(style.border_thickness, style.border_color)
    } else {
        egui::Stroke::NONE
    };

    egui::Frame::NONE
        .fill(background_color(&style.background))
        .inner_margin(style.padding)
        .outer_margin(style.margin)
        .stroke(stroke)
        .corner_radius(egui::CornerRadius::same(style.corner_radius))
}

/// Window that holds one element; the frame comes from the element's style.
fn element_window(title: &str, customize: bool, style: &ElementStyle, area: egui::Rect) -> egui::Window<'static> {
    egui::Window::new(title)
        .frame(element_frame(style))
        // Keep elements inside the central panel, so they never cover
        // the settings panel or the menu bar.
        .constrain_to(area)
        // Positions always refer to the top-centre point of the element,
        // so centred layouts stay centred when the text width changes.
        .pivot(egui::Align2::CENTER_TOP)
        .movable(customize)
        // Never resizable: the window always fits its content exactly, so the
        // background follows padding, margin and font size. (A resizable window
        // remembers its own size and the background stopped matching the content.)
        // Font scaling is done with our own handle in `scaled_element`.
        .resizable(false)
        // No title bar: showing it in customize mode made every element taller
        // and shifted the layout. Elements are dragged by their body instead.
        .title_bar(false)
        .collapsible(false)
}

/// Returns true if it was double-clicked while customizing.
fn scaled_element(
    ctx: &egui::Context,
    area: egui::Rect,
    id: ElementId,
    customize: bool,
    snap: Option<f32>,
    fit: bool,
    style: &mut ElementStyle,
    add_contents: impl FnOnce(&mut egui::Ui, &ElementStyle),
) -> bool {
    let mut double_clicked = false;

    // Saved position, or the default layout when the element was never moved.
    let default = default_position(id, area);
    let pos = style.pos.unwrap_or(default);

    // While the mouse button is held, egui moves the window (drag).
    // Otherwise we place it exactly at the saved (possibly snapped) position.
    let pointer_down = ctx.input(|i| i.pointer.any_down());

    let mut window = element_window(id.title(), customize, style, area);
    window = if customize && pointer_down {
        window.default_pos(pos) // can be dragged
    } else {
        window.current_pos(pos) // exactly here
    };

    let shown = window.show(ctx, |ui| {
        // Never wrap text inside an element: "25:00" must stay on one line.
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

        let current = style.clone();
        let size = current.font_size;

        let used = ui.scope(|ui| add_contents(ui, &current)).response.rect;

        if customize {
            let click = ui
                .interact(used, ui.id().with("edit"), egui::Sense::click())
                .on_hover_text(format!("{}: drag to move, double-click to edit", id.title()));
            if click.double_clicked() {
                double_clicked = true;
            }
        }

        // Scale handle: drag the small corner at the bottom-right of the content
        // to make the text bigger or smaller.
        if customize && fit {
            let handle_size = 12.0;
            let handle_rect = egui::Rect::from_min_max(
                used.right_bottom() - egui::vec2(handle_size, handle_size),
                used.right_bottom(),
            );

            let handle = ui
                .interact(handle_rect, ui.id().with("scale"), egui::Sense::drag())
                .on_hover_cursor(egui::CursorIcon::ResizeNwSe);

            if handle.dragged() {
                let d = handle.drag_delta();
                // Relative change of width and height, averaged.
                let factor = 1.0
                    + (d.x / used.width().max(1.0) + d.y / used.height().max(1.0)) / 2.0;
                style.font_size = (size * factor).clamp(8.0, 400.0);
                ctx.request_repaint();
            }

            // Two short diagonal lines, like a normal window's resize corner.
            let color = if handle.hovered() || handle.dragged() {
                egui::Color32::from_white_alpha(200)
            } else {
                egui::Color32::from_white_alpha(90)
            };
            let stroke = egui::Stroke::new(1.0_f32, color);
            let c = handle_rect.right_bottom();
            for off in [4.0, 8.0] {
                ui.painter().line_segment(
                    [c - egui::vec2(off, 0.0), c - egui::vec2(0.0, off)],
                    stroke,
                );
            }
        }
    });

    // While customizing, remember the position once the element has been moved.
    // Elements that were never moved keep `None` and follow the default layout,
    // which re-centres itself when the app window is resized.
    if customize {
        if let Some(inner) = shown {
            let rect = inner.response.rect;
            let current = rect.center_top();

            if style.pos.is_some() || (current - default).length() > 1.0 {
                // Snap once the element is dropped (mouse released).
                style.pos = Some(match snap {
                    Some(grid) if !pointer_down => snap_point(current, area, grid),
                    _ => current,
                });
            }

            // Thin outline so you can see each element's box while customizing
            // (drawn on top, so it doesn't change the element's size).
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("customize_outlines"),
            ));
            painter.rect_stroke(
                rect,
                egui::CornerRadius::ZERO,
                egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(60)),
                egui::StrokeKind::Outside,
            );
        }
    }

    double_clicked
}

/// Bar chart of one week: one bar per day, minutes above each bar,
/// day names underneath. Today's bar is drawn in a stronger colour.
fn week_chart(ui: &mut egui::Ui, week: &WeekStats, today: NaiveDate) {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

    let size = egui::vec2(320.0, 150.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter_at(rect);

    let label_height = 16.0; // day names
    let value_height = 16.0; // minutes above the bars
    let bottom = rect.bottom() - label_height;
    let chart_height = size.y - label_height - value_height;

    // At least one hour on the scale, so a single short block isn't a full-height bar.
    let max = week.per_day.iter().copied().max().unwrap_or(0).max(60 * 60) as f32;

    let slot = size.x / 7.0;
    let bar_width = slot * 0.6;

    let text_color = ui.visuals().text_color();
    let weak_color = ui.visuals().weak_text_color();
    let bar_color = ui.visuals().selection.bg_fill.gamma_multiply(0.6);
    let today_color = ui.visuals().selection.bg_fill;

    for (i, &seconds) in week.per_day.iter().enumerate() {
        let day = week.monday + Days::new(i as u64);
        let cx = rect.left() + slot * (i as f32 + 0.5);
        let height = chart_height * seconds as f32 / max;

        let bar = egui::Rect::from_min_max(
            egui::pos2(cx - bar_width / 2.0, bottom - height),
            egui::pos2(cx + bar_width / 2.0, bottom),
        );
        let color = if day == today { today_color } else { bar_color };
        painter.rect_filled(bar, egui::CornerRadius::same(2), color);

        if seconds > 0 {
            painter.text(
                egui::pos2(cx, bar.top() - 2.0),
                egui::Align2::CENTER_BOTTOM,
                format!("{}m", seconds / 60),
                egui::FontId::proportional(11.0),
                text_color,
            );
        }

        painter.text(
            egui::pos2(cx, rect.bottom()),
            egui::Align2::CENTER_BOTTOM,
            DAYS[i],
            egui::FontId::proportional(12.0),
            if day == today { text_color } else { weak_color },
        );
    }

    // Base line.
    painter.line_segment(
        [egui::pos2(rect.left(), bottom), egui::pos2(rect.right(), bottom)],
        egui::Stroke::new(1.0_f32, weak_color),
    );
}

/// Rounds a point to the nearest grid line, counting from the panel's top-left corner.
fn snap_point(p: egui::Pos2, area: egui::Rect, grid: f32) -> egui::Pos2 {
    let snap = |v: f32, origin: f32| origin + ((v - origin) / grid).round() * grid;
    egui::pos2(snap(p.x, area.left()), snap(p.y, area.top()))
}

/// Faint dots on every grid point, drawn under the elements.
fn draw_grid(ui: &egui::Ui, area: egui::Rect, grid: f32) {
    let color = egui::Color32::from_white_alpha(25);
    let painter = ui.painter();

    let mut y = area.top();
    while y <= area.bottom() {
        let mut x = area.left();
        while x <= area.right() {
            painter.circle_filled(egui::pos2(x, y), 1.0, color);
            x += grid;
        }
        y += grid;
    }
}

/// Default layout: a centred column (phase, blocks, timer)
/// with the three buttons in one row underneath.
/// Returns the top-centre point of the element inside `area` (the central panel).
fn default_position(id: ElementId, area: egui::Rect) -> egui::Pos2 {
    let cx = area.center().x;
    let top = area.top();
    let at = |dx: f32, y: f32| egui::pos2(cx + dx, top + y);

    match id {
        ElementId::Phase => at(0.0, 20.0),
        ElementId::Blocks => at(0.0, 75.0),
        ElementId::Timer => at(0.0, 110.0),
        ElementId::MainButton => at(-120.0, 215.0),
        ElementId::SkipButton => at(0.0, 215.0),
        ElementId::ResetButton => at(120.0, 215.0),
    }
}

fn styled_text(text: impl Into<String>, s: &ElementStyle) -> egui::RichText {
    egui::RichText::new(text)
        .size(s.font_size)
        .family(s.font.family())
        .color(s.text_color)
}

/// One row with four fields: left, top, right, bottom.
/// Returns true if any value changed.
fn margin_editor(ui: &mut egui::Ui, label: &str, margin: &mut egui::Margin) -> bool {
    let mut changed = false;

    ui.horizontal(|ui| {
        ui.label(label);

        for (prefix, value) in [
            ("L ", &mut margin.left),
            ("T ", &mut margin.top),
            ("R ", &mut margin.right),
            ("B ", &mut margin.bottom),
        ] {
            changed |= ui
                .add(egui::DragValue::new(value).range(0..=127).prefix(prefix))
                .changed();
        }
    });

    changed
}

fn background_editor(ui: &mut egui::Ui, background: &mut BackgroundStyle) {
    let is_image = matches!(background, BackgroundStyle::Image { .. });

    ui.horizontal(|ui| {
        ui.label("Type");
        if ui.selectable_label(!is_image, "Colour").clicked() && is_image {
            *background = BackgroundStyle::Color(egui::Color32::from_gray(27));
        }
        if ui.selectable_label(is_image, "Image").clicked() && !is_image {
            *background = BackgroundStyle::Image { path: String::new() };
        }
    });

    match background {
        BackgroundStyle::Color(color) => {
            ui.horizontal(|ui| {
                ui.label("Colour");
                ui.color_edit_button_srgba(color);
            });
        }
        BackgroundStyle::Image { path } => {
            // Native "open file" dialog (Finder on macOS).
            if ui.button("Choose image…").clicked() {
                if let Some(file) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg"])
                    .pick_file()
                {
                    *path = file.display().to_string();
                }
            }
        }
    }
}