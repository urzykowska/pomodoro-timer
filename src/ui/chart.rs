//! Weekly bar chart for the statistics window.

use chrono::{Days, NaiveDate};

use crate::stats::WeekStats;

/// Bar chart of one week: one bar per day, minutes above each bar,
/// day names underneath. Today's bar is drawn in a stronger colour.
pub fn week_chart(ui: &mut egui::Ui, week: &WeekStats, today: NaiveDate) {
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
