//! The main screen: background, grid and the six timer elements.

use std::time::Instant;

use crate::settings::ElementId;
use crate::style::BackgroundStyle;
use crate::timer::{Phase, TimerState};
use crate::ui::elements::{draw_grid, scaled_element, styled_text};

use super::PomodoroApp;

impl PomodoroApp {
    pub(super) fn timer_view(&mut self, ctx: &egui::Context, now: Instant) {
        let panel_fill = match &self.styles.app_background {
            BackgroundStyle::Color(color) => *color,
            BackgroundStyle::Image { .. } => ctx.style().visuals.panel_fill,
        };
        let panel_frame = egui::Frame::central_panel(&ctx.style()).fill(panel_fill);

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ctx, |ui| {
                let panel_rect = ui.clip_rect();

                if let BackgroundStyle::Image { path } = &self.styles.app_background
                    && !path.is_empty()
                {
                    egui::Image::new(format!("file://{path}")).paint_at(ui, panel_rect);
                }

                // Grid used while customizing (None = snapping off).
                let snap = (self.customize && self.snap_to_grid).then_some(self.grid_size);
                if let Some(grid) = snap {
                    draw_grid(ui, panel_rect, grid);
                }

                if self.customize {
                    let bg = ui.interact(
                        panel_rect,
                        ui.id().with("app_background"),
                        egui::Sense::click(),
                    );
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

                if scaled_element(
                    ctx,
                    panel_rect,
                    ElementId::Phase,
                    self.customize,
                    snap,
                    &mut self.styles.phase,
                    |ui, s| {
                        ui.label(styled_text(phase_name, s));
                    },
                ) {
                    self.editing = Some(ElementId::Phase);
                }

                if scaled_element(
                    ctx,
                    panel_rect,
                    ElementId::Timer,
                    self.customize,
                    snap,
                    &mut self.styles.timer,
                    |ui, s| {
                        ui.label(styled_text(format_mm_ss(remaining), s));
                    },
                ) {
                    self.editing = Some(ElementId::Timer);
                }

                if scaled_element(
                    ctx,
                    panel_rect,
                    ElementId::Blocks,
                    self.customize,
                    snap,
                    &mut self.styles.blocks,
                    |ui, s| {
                        ui.label(styled_text(
                            format!("Blocks finished: {}", self.timer.completed_work_blocks),
                            s,
                        ));
                    },
                ) {
                    self.editing = Some(ElementId::Blocks);
                }

                // Buttons:
                if scaled_element(
                    ctx,
                    panel_rect,
                    ElementId::MainButton,
                    self.customize,
                    snap,
                    &mut self.styles.main_button,
                    |ui, s| match self.timer.state {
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
                    },
                ) {
                    self.editing = Some(ElementId::MainButton);
                }

                // Reset
                if scaled_element(
                    ctx,
                    panel_rect,
                    ElementId::ResetButton,
                    self.customize,
                    snap,
                    &mut self.styles.reset_button,
                    |ui, s| {
                        if ui.button(styled_text("Reset", s)).clicked() {
                            self.timer.reset();
                        }
                    },
                ) {
                    self.editing = Some(ElementId::ResetButton);
                }

                // Skip
                if scaled_element(
                    ctx,
                    panel_rect,
                    ElementId::SkipButton,
                    self.customize,
                    snap,
                    &mut self.styles.skip_button,
                    |ui, s| {
                        if ui.button(styled_text("Skip", s)).clicked() {
                            self.timer.skip(now, &self.settings);
                        }
                    },
                ) {
                    self.editing = Some(ElementId::SkipButton);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    egui::warn_if_debug_build(ui);
                });
            });
    }
}

fn format_mm_ss(d: std::time::Duration) -> String {
    // Round up, so the display shows 25:00 at the start and 00:01 in the last second.
    let total_secs = d.as_millis().div_ceil(1000);
    let minutes = total_secs / 60;
    let seconds = total_secs % 60;
    format!("{:02}:{:02}", minutes, seconds)
}
