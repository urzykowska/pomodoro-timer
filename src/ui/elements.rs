//! Movable, styled timer elements: the window around each element,
//! its frame, the default layout and grid snapping.

use crate::settings::ElementId;
use crate::style::{BackgroundStyle, ElementStyle};

/// Colour used to fill the element's frame.
/// Image backgrounds are not drawn yet, so they fall back to transparent.
pub fn background_color(background: &BackgroundStyle) -> egui::Color32 {
    match background {
        BackgroundStyle::Color(color) => *color,
        BackgroundStyle::Image { .. } => egui::Color32::TRANSPARENT,
    }
}

/// Builds the element's frame from its style:
/// background, margin, padding, border and corner radius.
pub fn element_frame(style: &ElementStyle) -> egui::Frame {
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
pub fn element_window(title: &str, customize: bool, style: &ElementStyle, area: egui::Rect) -> egui::Window<'static> {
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
pub fn scaled_element(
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

pub fn styled_text(text: impl Into<String>, s: &ElementStyle) -> egui::RichText {
    egui::RichText::new(text)
        .size(s.font_size)
        .family(s.font.family())
        .color(s.text_color)
}

/// Default layout: a centred column (phase, blocks, timer)
/// with the three buttons in one row underneath.
/// Returns the top-centre point of the element inside `area` (the central panel).
pub fn default_position(id: ElementId, area: egui::Rect) -> egui::Pos2 {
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

/// Rounds a point to the nearest grid line, counting from the panel's top-left corner.
pub fn snap_point(p: egui::Pos2, area: egui::Rect, grid: f32) -> egui::Pos2 {
    let snap = |v: f32, origin: f32| origin + ((v - origin) / grid).round() * grid;
    egui::pos2(snap(p.x, area.left()), snap(p.y, area.top()))
}

/// Faint dots on every grid point, drawn under the elements.
pub fn draw_grid(ui: &egui::Ui, area: egui::Rect, grid: f32) {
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
