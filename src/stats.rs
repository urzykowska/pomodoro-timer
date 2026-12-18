use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Datelike, Days, Local, NaiveDate};
use serde::{Serialize, Deserialize};

pub const HISTORY_FILE: &str = "history.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub ended_at: DateTime<local>,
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
    pub monday: NaiveDate, // monday of this week
    pub per_day: [u64; 7], // seconds of work per day
    pub sessions: usize, // number of finished work blocks in the week
    pub total: u64, // seconds of work in the whole week
    pub days_counted: u32, // number of days the averagee is taken over
    pub daily_average: u64 // average seconds of work per day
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
                    format!("Could not read {} ({e})", path.display())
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

// monday of the week that contains 'date'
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