//! The task list window (toggled with "Tasks" in the menu bar).

use super::PomodoroApp;

impl PomodoroApp {
    pub(super) fn tasks_window(&mut self, ctx: &egui::Context) {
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
                            egui::TextEdit::singleline(&mut self.new_task_title)
                                .hint_text("New task")
                                .desired_width(190.0),
                        );
                        let enter =
                            field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let add = ui
                            .add_enabled(
                                !self.new_task_title.trim().is_empty(),
                                egui::Button::new("Add"),
                            )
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
                        self.tasks.active_count(),
                        self.tasks.done_count()
                    ));
                    ui.separator();

                    let mut to_toggle = None;
                    let mut to_delete = None;

                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            if self.tasks.is_empty() {
                                ui.weak("No tasks yet");
                            }

                            for task in self.tasks.tasks() {
                                ui.horizontal(|ui| {
                                    let mut done = task.done;
                                    let title = if task.done {
                                        egui::RichText::new(&task.title).strikethrough().weak()
                                    } else {
                                        egui::RichText::new(&task.title)
                                    };

                                    if ui.checkbox(&mut done, title).changed() {
                                        to_toggle = Some(task.id);
                                    }

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .small_button("X")
                                                .on_hover_text("Delete")
                                                .clicked()
                                            {
                                                to_delete = Some(task.id);
                                            }
                                        },
                                    );
                                });
                            }
                        });

                    if let Some(id) = to_toggle {
                        self.tasks.toggle_done(id);
                        self.save_tasks();
                    }
                    
                    if let Some(id) = to_delete {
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
    }
}
