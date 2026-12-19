//! Edit windows opened by double-clicking an element or the background in customize mode.

use crate::style::{BackgroundStyle, FontChoice};
use crate::ui::editors::{background_editor, margin_editor};

use super::PomodoroApp;

impl PomodoroApp {
    pub(super) fn editor_windows(&mut self, ctx: &egui::Context) {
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
                            ui.selectable_value(
                                &mut style.font,
                                FontChoice::Proportional,
                                "Proportional",
                            );
                            ui.selectable_value(
                                &mut style.font,
                                FontChoice::Monospace,
                                "Monospace",
                            );
                        });

                    ui.horizontal(|ui| {
                        ui.label("Font size");
                        ui.add(
                            egui::DragValue::new(&mut style.font_size)
                                .range(8.0..=400.0)
                                .speed(0.5),
                        );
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
