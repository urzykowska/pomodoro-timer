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

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct FourSides {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl FourSides {
    /// same value in each field 
    pub fn all(value: f32) -> Self {
        Self { left: value, right: value, top: value, bottom: value }
    }

    /// symmetrical arrangement
    pub fn symmetric(val_top_bottom: f32, val_right_left: f32) -> Self{
        Self {left: val_right_left, right: val_right_left, top: val_top_bottom, bottom: val_top_bottom}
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

    pub margin: FourSides,
    pub padding: FourSides,

    pub border_visibility: bool,
    pub border_color: egui::Color32,
    pub border_thickness: f32,

    pub corner_radius: f32,
}

impl Default for ElementStyle {
    fn default() -> Self {
        Self {
            font_size: 20.0,
            font: FontChoice::Monospace,
            text_color: egui::Color32::LIGHT_GRAY,

            background: BackgroundStyle::default(),

            margin: FourSides::all(4.0),
            padding: FourSides::all(8.0),

            border_visibility: true,
            border_color: egui::Color32::LIGHT_GRAY,
            border_thickness: 1.0,

            corner_radius: 0.1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElementId {
    Phase,
    Timer,
    Blocks,
    MainButton,
    ResetButton,
    SkipButton,
}

impl ElementId {
    pub fn title(self) -> &'static str {
        match self {
            ElementId::Phase => "Phase",
            ElementId::Timer => "Timer",
            ElementId::Blocks => "Blocks",
            ElementId::MainButton => "Main button",
            ElementId::ResetButton => "Reset button",
            ElementId::SkipButton => "Skip button",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Styles {
    pub phase: ElementStyle,
    pub timer: ElementStyle,
    pub blocks: ElementStyle,
    pub main_botton: ElementStyle,
    pub reset_button: ElementStyle,
    pub skip_button: ElementStyle,
}

impl Default for Styles {
    fn default() -> Self {
        Self {
            phase: ElementStyle {
                font_size: 28.0,
                ..Default::default()
            },
            timer: ElementStyle {
                font_size: 64.0,
                font: FontChoice::Monospace,
                ..Default::default()
            },
            blocks: ElementStyle::default(),
            main_botton: ElementStyle::default(),
            reset_button: ElementStyle::default(),
            skip_button: ElementStyle::default(),
        }
    }
}

impl Styles {
    pub fn get_mut(&mut self, id: ElementId) -> &mut ElementStyle {
        match id {
            ElementId::Phase => &mut self.phase,
            ElementId::Timer => &mut self.timer,
            ElementId::Blocks => &mut self.blocks,
            ElementId::MainButton => &mut self.main_botton,
            ElementId::ResetButton => &mut self.reset_button,
            ElementId::SkipButton => &mut self.skip_button,
        }
    }
}