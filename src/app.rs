use std::time::{Duration, Instant};

use crate::settings::Settings;
use crate::timer::{Phase, Timer, TimerState};
use crate::style::{ElementId, ElementStyle, FontChoice, Styles};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct TemplateApp {
    label: String,

    #[serde(skip)]
    show_settings: bool,
    settings: Settings,

    #[serde(skip)]
    timer: Timer,

    #[serde(skip)]
    customize: bool,

    styles: Styles,

    #[serde(skip)]
    editing: Option<ElementId> // which element's edit window is open
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            label: "Hello World!".to_owned(),
            show_settings: false,
            settings: Settings::default(),

            timer: Timer::new(),
            timer_size: 64.0,

            customize: false,
        }
    }
}

impl TemplateApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Load previous app state (if any).
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for TemplateApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();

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
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let phase_name = match self.timer.phase {
                Phase::Work => "Work",
                Phase::ShortBreak => "Short break",
                Phase::LongBreak => "Long break",
            };

            element_window("Phase name", self.customize, ctx)
                .show(ctx, |ui| {
                    ui.heading(phase_name);
            });

            let remaining = self.timer.remaining(now, &self.settings);
            
            if scaled_element(ctx, ElementId::Phase, self.customize, &mut self.styles.phase, |ui, s| {
                ui.heading(phase_name);
            }) {
                self.editing = Some(ElementId::Phase);
            }

            if scaled_element(ctx, ElementId::Timer, self.customize, &mut self.styles.timer, |ui, s| {
                ui.label(styled_text(format_mm_ss(remaining), s));
            }) {
                self.editing = Some(ElementId::Timer);
            }
            
            if scaled_element(ctx, ElementId::Blocks, self.customize, &mut self.styles.timer, |ui, s| {
                ui.label(format!("Blocks finished: {}", self.timer.completed_work_blocks));
            }) {
                self.editing = Some(ElementId::Blocks);
            }
            
            // Buttons:
            if scaled_element(ctx, ElementId::MainButton, self.customize, &mut self.styles.buttons, |ui, s| {
                match self.timer.state {
                    TimerState::Idle => {
                        if ui.button(styled_text(self.texts.start.as_str(), s)).clicked() {
                            self.timer.start(now);
                        }
                    }
                    TimerState::Running { .. } => {
                        if ui.button(styled_text(self.texts.pause.as_str(), s)).clicked() {
                            self.timer.pause(now);
                        }
                    }
                    TimerState::Paused { .. } => {
                        if ui.button(styled_text(self.texts.resume.as_str(), s)).clicked() {
                            self.timer.resume(now);
                        }
                    }
                }
            }) {
                self.editing = Some(ElementId::MainButton);
            }

            // Button 2: Reset
            if scaled_element(ctx, ElementId::ResetButton, self.customize, &mut self.styles.buttons, |ui, s| {
                if ui.button(styled_text(self.texts.reset.as_str(), s)).clicked() {
                    self.timer.reset();
                }
            }) {
                self.editing = Some(ElementId::ResetButton);
            }

            // Button 3: Skip
            if scaled_element(ctx, ElementId::SkipButton, self.customize, &mut self.styles.buttons, |ui, s| {
                if ui.button(styled_text(self.texts.skip.as_str(), s)).clicked() {
                    self.timer.skip(now, &self.settings);
                }
            }) {
                self.editing = Some(ElementId::SkipButton);
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                egui::warn_if_debug_build(ui);
            });

        });

        if let Some(id) = self.editing {
            let mut open = true;

            egui::Window::new(format!("Edit: {}", id.title()))
                .open(&mut open)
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
                        ui.label("Text colour");
                        ui.color_edit_button_srgba(&mut style.text_color);
                    });

                    ui.horizontal(|ui| {
                        ui.label("Background");
                        ui.color_edit_button_srgba(&mut style.background);
                    });
                });

            if !open || !self.customize {
                self.editing = None;
            }
        }

        if self.show_settings {
            egui::SidePanel::right("settings")
                .default_width(300.0)
                .min_width(200.0)
                .max_width(400.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Settings");
                    ui.label("Work");
                    ui.add(
                        egui::Slider::new(&mut self.settings.work_min, 1..=120)
                    );
                    ui.label("Short break");
                    ui.add(
                        egui::Slider::new(&mut self.settings.short_break_min, 1..=120)
                    );
                    ui.label("Long break");
                    ui.add(
                        egui::Slider::new(&mut self.settings.long_break_min, 1..=120)
                    );
                    ui.label("Blocks before long break");
                    ui.add(
                        egui::Slider::new(&mut self.settings.blocks_before_long, 1..=20)
                    );
                
                    ui.end_row();

                    ui.checkbox(&mut self.customize, "customize");
                    ui.end_row();

            });
        }
    }
}

fn format_mm_ss(d: std::time::Duration) -> String {
    let total_secs = (d.as_millis() + 999) / 1000;
    let minutes = total_secs / 60;
    let seconds = total_secs % 60;
    format!("{:02}:{:02}", minutes, seconds)
}

fn element_window(title: &str, customize: bool, ctx: &egui::Context, background: egui::Color32) -> egui::Window<'static> {
    let frame = egui::Frame::NONE.fill(background);

    egui::Window::new(title)
        .frame(frame)
        .movable(customize)
        .resizable(customize)
        .title_bar(customize)
        .collapsible(false)
}

/*fn text_element(ctx: &egui::Context, title: &str, customize: bool, font_size: &mut f32, text: &str, measure: &str, family: egui::FontFamily) {
    element_window(title, customize, ctx).show(ctx, |ui| {
        if customize {
            *font_size = fitted_font_size(ui, measure, ui.available_size(), family.clone());
        }
        ui.label(
            egui::RichText::new(text).size(*font_size).family(family),
        );
    });
}*/

// Returns true if it was double-clicked while customizing
fn scaled_element(ctx: &egui::Context, id: ElementId, customize: bool, style: &mut ElementStyle, add_contents: impl FnOnce(&mut egui::Ui, ElementStyle)) -> bool {
    let mut double_clicked = false;

    element_window(id.title(), customize, ctx, style.background).show(ctx, |ui| {
        let available = ui.available_size();
        let current = *style;
        let size = current.font_size;

        let used = ui.scope(|ui| add_contents(ui, current)).response.rect;

        if customize {
            let click = ui.interact(used, ui.id().with("edit"), egui::Sense::click());
            if click.double_clicked() {
                double_clicked = true;
            }

            // fit the font size to the window
            let used_size = used.size();
            if used_size.x > 0.0 && used_size.y > 0.0 {
                let scale = (available.x / used_size.x).min(available.y / used_size.y);
                let new_size = (size * scale * 0.98).clamp(8.0, 400.0);
                if (new_size - size).abs() > 0.5 {
                    style.font_size = new_size;
                    ctx.request_repaint();
                }
            }
        }
    });

    double_clicked
}

fn styled_text(text: impl Into<String>, s: ElementStyle) -> egui::RichText {
    egui::RichText::new(text).size(s.font_size).family(s.font.family()).color(s.text_color)
}

fn fitted_font_size(ui: &egui::Ui, text: &str, space: egui::Vec2, family: egui::FontFamily) -> f32 {
    let base = 100.0;
    // todo!() change font color
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::new(base, family),
        egui::Color32::WHITE,
    );
    let size = galley.size();
    let scale = (space.x / size.x).min(space.y / size.y);
    (base * scale * 0.9).max(8.0)
}