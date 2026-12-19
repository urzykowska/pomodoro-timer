//! The statistics window (toggled with "Stats" in the menu bar).

use chrono::{Datelike, Days, Local};

use crate::stats::{format_hm, monday_of};
use crate::ui::chart::week_chart;

use super::PomodoroApp;

impl PomodoroApp {
    pub(super) fn stats_window(&mut self, ctx: &egui::Context) {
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

                    egui::Grid::new("stats_summary")
                        .num_columns(2)
                        .show(ui, |ui| {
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
                        ui.weak(format!(
                            "Average over the {} days so far.",
                            week.days_counted
                        ));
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
    }
}
