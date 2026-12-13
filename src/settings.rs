use std::time::Duration;
use serde::{Deserialize, Serialize};
use crate::timer::Phase;
use crate::style::{ElementStyle, FontChoice};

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

