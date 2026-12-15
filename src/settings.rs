use std::time::Duration;
use serde::{Deserialize, Serialize};
use crate::timer::Phase;
use crate::style::{ElementStyle, FontChoice, BackgroundStyle};

#[derive(Serialize, Deserialize)]
pub struct Settings {
    pub work_min: u32,
    pub short_break_min: u32,
    pub long_break_min: u32,
    pub blocks_before_long: u32,
    pub auto_start_next: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            work_min: 25,
            short_break_min: 5,
            long_break_min: 15,
            blocks_before_long: 4,
            auto_start_next: true,
        }
    }
}

impl Settings {
    pub fn duration_for(&self, phase: Phase) -> Duration {
        let minutes = match phase {
            Phase::Work => self.work_min,
            Phase::ShortBreak => self.short_break_min,
            Phase::LongBreak => self.long_break_min,
        };
        Duration::from_secs(minutes as u64 * 60)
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
    pub main_button: ElementStyle,
    pub reset_button: ElementStyle,
    pub skip_button: ElementStyle,
    pub app_background: BackgroundStyle,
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
            main_button: ElementStyle::default(),
            reset_button: ElementStyle::default(),
            skip_button: ElementStyle::default(),
            app_background: BackgroundStyle::default(),
        }
    }
}

impl Styles {
    pub fn get_mut(&mut self, id: ElementId) -> &mut ElementStyle {
        match id {
            ElementId::Phase => &mut self.phase,
            ElementId::Timer => &mut self.timer,
            ElementId::Blocks => &mut self.blocks,
            ElementId::MainButton => &mut self.main_button,
            ElementId::ResetButton => &mut self.reset_button,
            ElementId::SkipButton => &mut self.skip_button,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ElementConfig {
    pub style: ElementStyle,
    /// Either the user's own text or the default one
    pub label: Option<String>,
}

impl ElementConfig {
    /// Default label, given style
    pub fn with_style(style: ElementStyle) -> Self {
        Self { style: style, label: None }
    }

    pub fn label_or<'a>(&'a self, default: &'a str) -> &'a str {
        self.label.as_deref().unwrap_or(default)
    }
}