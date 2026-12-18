//! The settings window: timer options, customize mode, grid and saved layouts.

use crate::settings::Styles;

use super::PomodoroApp;

impl PomodoroApp {
    pub(super) fn settings_window(&mut self, ctx: &egui::Context) {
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
    }
}
