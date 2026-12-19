use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Datelike, Days, Local, NaiveDate};
use serde::{Deserialize, Serialize};

pub const HISTORY_FILE: &str = "history.json";

/// One finished work block.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub ended_at: DateTime<Local>,
    /// Work block duration.
    pub seconds: u64,
}

impl SessionRecord {
    pub fn date(&self) -> NaiveDate {
        self.ended_at.date_naive()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    sessions: Vec<SessionRecord>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WeekStats {
    pub monday: NaiveDate,
    pub per_day: [u64; 7],
    pub sessions: usize,
    pub total: u64,
    pub days_counted: u32,
    pub daily_average: u64,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, ended_at: DateTime<Local>, length: Duration) {
        self.sessions.push(SessionRecord {
            ended_at,
            seconds: length.as_secs(),
        });
    }

    /// Calculate weekly statistics.
    pub fn week_stats(&self, monday: NaiveDate, today: NaiveDate) -> WeekStats {
        let sunday = monday + Days::new(6);
        let mut per_day = [0u64; 7];
        let mut sessions = 0;

        for s in &self.sessions {
            let date = s.date();
            if date >= monday && date <= sunday {
                let index = date.weekday().num_days_from_monday() as usize;
                per_day[index] += s.seconds;
                sessions += 1;
            }
        }

        let total: u64 = per_day.iter().sum();

        let days_counted = if today < monday {
            0
        } else if today > sunday {
            7
        } else {
            today.weekday().num_days_from_monday() + 1
        };

        let daily_average = if days_counted == 0 {
            0
        } else {
            total / days_counted as u64
        };

        WeekStats {
            monday,
            per_day,
            sessions,
            total,
            days_counted,
            daily_average,
        }
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(e) => return Err(e),
        };

        serde_json::from_str(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub fn load_or_backup(path: &Path) -> (Self, Option<String>) {
        match Self::load(path) {
            Ok(history) => (history, None),
            Err(e) => {
                let backup = with_suffix(path, "bak");
                let message = if fs::rename(path, &backup).is_ok() {
                    format!(
                        "Could not read {} ({e}). It was moved to {}.",
                        path.display(),
                        backup.display()
                    )
                } else {
                    format!("Could not read {} ({e}).", path.display())
                };
                (Self::new(), Some(message))
            }
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let tmp = with_suffix(path, "tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)
    }
}

pub fn monday_of(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.weekday().num_days_from_monday() as u64)
}

pub fn format_hm(seconds: u64) -> String {
    let minutes = seconds / 60;
    let (h, m) = (minutes / 60, minutes % 60);
    if h > 0 {
        format!("{h} h {m:02} min")
    } else {
        format!("{m} min")
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn at(y: i32, m: u32, d: u32, h: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(y, m, d, h, 0, 0).unwrap()
    }

    const BLOCK: Duration = Duration::from_secs(25 * 60);

    #[test]
    fn monday_of_any_day() {
        // 2026-12-14 is a Monday.
        assert_eq!(monday_of(date(2026, 12, 14)), date(2026, 12, 14));
        assert_eq!(monday_of(date(2026, 12, 17)), date(2026, 12, 14));
        assert_eq!(monday_of(date(2026, 12, 20)), date(2026, 12, 14));
        assert_eq!(monday_of(date(2026, 12, 21)), date(2026, 12, 21));
    }

    #[test]
    fn sessions_go_to_the_right_day() {
        let mut h = History::new();
        h.add(at(2026, 12, 14, 10), BLOCK); // Monday
        h.add(at(2026, 12, 14, 11), BLOCK); // Monday
        h.add(at(2026, 12, 16, 9), BLOCK); // Wednesday

        let w = h.week_stats(date(2026, 12, 14), date(2026, 12, 20));
        assert_eq!(w.per_day[0], 2 * 25 * 60);
        assert_eq!(w.per_day[1], 0);
        assert_eq!(w.per_day[2], 25 * 60);
        assert_eq!(w.sessions, 3);
        assert_eq!(w.total, 3 * 25 * 60);
    }

    #[test]
    fn other_weeks_are_ignored() {
        let mut h = History::new();
        h.add(at(2026, 12, 13, 10), BLOCK); // Sunday of the previous week
        h.add(at(2026, 12, 21, 10), BLOCK); // Monday of the next week

        let w = h.week_stats(date(2026, 12, 14), date(2026, 12, 30));
        assert_eq!(w.total, 0);
        assert_eq!(w.sessions, 0);
    }

    #[test]
    fn average_of_past_week_uses_seven_days() {
        let mut h = History::new();
        h.add(at(2026, 12, 14, 10), Duration::from_secs(7 * 60 * 60));

        let w = h.week_stats(date(2026, 12, 14), date(2026, 12, 30));
        assert_eq!(w.days_counted, 7);
        assert_eq!(w.daily_average, 60 * 60);
    }

    #[test]
    fn average_of_current_week_uses_days_so_far() {
        let mut h = History::new();
        h.add(at(2026, 12, 14, 10), Duration::from_secs(3 * 60 * 60));

        // Today is Wednesday → 3 days counted.
        let w = h.week_stats(date(2026, 12, 14), date(2026, 12, 16));
        assert_eq!(w.days_counted, 3);
        assert_eq!(w.daily_average, 60 * 60);
    }

    #[test]
    fn future_week_has_no_average() {
        let h = History::new();
        let w = h.week_stats(date(2027, 1, 4), date(2026, 12, 16));
        assert_eq!(w.days_counted, 0);
        assert_eq!(w.daily_average, 0);
    }

    #[test]
    fn formats_hours_and_minutes() {
        assert_eq!(format_hm(45 * 60), "45 min");
        assert_eq!(format_hm(125 * 60), "2 h 05 min");
        assert_eq!(format_hm(0), "0 min");
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = std::env::temp_dir().join(format!("pomodoro-stats-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("history.json");

        let mut h = History::new();
        h.add(at(2026, 12, 14, 10), BLOCK);
        h.save(&path).unwrap();

        let loaded = History::load(&path).unwrap();
        assert_eq!(loaded.sessions, h.sessions);
    }
}