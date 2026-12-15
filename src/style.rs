use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FontChoice{
    Proportional,
    Monospace,
}

impl FontChoice {
    pub fn family(self) -> egui::FontFamily {
        match self {
            FontChoice::Proportional => egui::FontFamily::Proportional,
            FontChoice::Monospace => egui::FontFamily::Monospace,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            FontChoice::Proportional => "Proportional",
            FontChoice::Monospace => "Monospace",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub enum BackgroundStyle{
    Color( egui::Color32 ),
    Image{ path: String }, // path to image
}

impl Default for BackgroundStyle {
    fn default() -> Self {
        BackgroundStyle::Color(egui::Color32::TRANSPARENT)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ElementStyle {
    pub font_size: f32,
    pub font: FontChoice,
    pub text_color: egui::Color32,

    pub background: BackgroundStyle,

    pub margin: egui::Margin,
    pub padding: egui::Margin,

    pub border_visibility: bool,
    pub border_color: egui::Color32,
    pub border_thickness: f32,

    pub corner_radius: u8,

    pub pos: Option<egui::Pos2>,
}

impl Default for ElementStyle {
    fn default() -> Self {
        Self {
            font_size: 20.0,
            font: FontChoice::Monospace,
            text_color: egui::Color32::LIGHT_GRAY,

            background: BackgroundStyle::default(),

            margin: egui::Margin::same(4),
            padding: egui::Margin::same(8),

            border_visibility: false,
            border_color: egui::Color32::LIGHT_GRAY,
            border_thickness: 1.0,

            corner_radius: 0,
            pos: None,
        }
    }
}