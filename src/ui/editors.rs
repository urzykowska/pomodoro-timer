//! Small reusable editor widgets used in the edit windows.

use crate::style::BackgroundStyle;

/// One row with four fields: left, top, right, bottom.
/// Returns true if any value changed.
pub fn margin_editor(ui: &mut egui::Ui, label: &str, margin: &mut egui::Margin) -> bool {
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

pub fn background_editor(ui: &mut egui::Ui, background: &mut BackgroundStyle) {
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
