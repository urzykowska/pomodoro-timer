use std::{fs, io};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use egui::Event::Text;
use egui::accesskit::ActionData::SetScrollOffset;
use serde::{Deserialize, Serialize};
 
pub const TASK_FILE: &str = "tasks.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub created_at: DateTime<Local>,
    #[serde(default)]
    pub completed_at: Option<DateTime<Local>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskList {
    tasks: Vec<Task>,
    next_id: u64,
}

impl TaskList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    /// Number of tasks that are not done yet
    pub fn active_count(&self) -> usize {
        self.tasks.iter().filter(|t| !t.done).count()
    }

    /// Number of finished tasks
    pub fn done_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.done).count()
    }

    pub fn add(&mut self, title: &str) -> Option<u64>{
        let title = title.trim();
        if title.is_empty() {
            return None;
        }

        let id = self.next_id;
        self.next_id += 1;

        self.tasks.push(Task {
            id,
            title: title.to_owned(),
            done: false,
            created_at: Local::now(),
            completed_at: None,
        });

        Some(id)
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        self.tasks.len() != before
    }

    pub fn set_done(&mut self, id: u64, done: bool) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                if task.done != done {
                    task.done = done;
                    task.completed_at = if done {Some(Local::now())} else { None };
                }
                true
            }
            None => false,
        }
    }

    pub fn toggle_done(&mut self, id: u64) -> bool {
        match self.tasks.iter().find(|t| t.id == id) {
            Some(task) => {
                let done = !task.done;
                self.set_done(id, done)
            }
            None => false,
        }
    }

    /// Removes all finished tasks, returns how many were removed
    pub fn clear_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        before - self.tasks.len()
    }

    /// Loads the list from a JSON file
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(e) => return Err(e),
        };
        let mut list: TaskList = serde_json::from_str(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        list.repair_next_id();
        Ok(list)
    }

    pub fn load_or_backup(path: &Path) -> (Self, Option<String>) {
        match Self::load(path) {
            Ok(list) => (list, None),
            Err(e) => {
                let backup = backup_path(path);
                let moved = fs::rename(path, &backup).is_ok();
                let message = if moved {
                    format!(
                        "Could not read {} ({e}). It was moved to {} and a new list was started.",
                        path.display(),
                        backup.display()
                    )
                } else {
                    format!("Coudl not read {} ({e}). Starting with an empty list", path.display())
                };
                (Self::new(), Some(message))
            }
        }
    }
    
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let tmp = tmp_path(path);
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)
    }

    fn repair_next_id(&mut self) {
        let max_id = self.tasks.iter().map(|t| t.id).max();
        if let Some(max_id) = max_id {
            self.next_id = self.next_id.max(max_id + 1);
        }
    }
}

fn tmp_path(path: &Path) -> PathBuf {
    with_suffix(path, "tmp")
}

fn backup_path(path: &Path) -> PathBuf {
    with_suffix(path, "bak")
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}