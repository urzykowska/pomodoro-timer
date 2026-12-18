//! Task manager: creating, removing and completing tasks,
//! plus saving the list to a local JSON file.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

/// Default file the task list is saved to (in the folder the app is started from).
pub const TASK_FILE: &str = "tasks.json";

/// A single task.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    /// Unique number, never reused within one list.
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub created_at: DateTime<Local>,
    /// When the task was marked as done; `None` while it is still open.
    #[serde(default)]
    pub completed_at: Option<DateTime<Local>>,
}

/// The whole list of tasks. This is exactly what is stored in `tasks.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskList {
    tasks: Vec<Task>,
    /// Id for the next new task. Kept in the file so ids are not reused
    /// after a task is deleted.
    next_id: u64,
}

impl TaskList {
    pub fn new() -> Self {
        Self::default()
    }

    /// All tasks, in the order they were added.
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    /// Number of tasks that are not done yet.
    pub fn active_count(&self) -> usize {
        self.tasks.iter().filter(|t| !t.done).count()
    }

    /// Number of finished tasks.
    pub fn done_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.done).count()
    }

    /// Adds a new task. Surrounding spaces are removed; an empty title is ignored.
    /// Returns the id of the new task, or `None` if nothing was added.
    pub fn add(&mut self, title: &str) -> Option<u64> {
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

    /// Removes the task with this id. Returns `true` if a task was removed.
    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        self.tasks.len() != before
    }

    /// Marks a task as done or not done. Returns `true` if the task exists.
    pub fn set_done(&mut self, id: u64, done: bool) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                if task.done != done {
                    task.done = done;
                    task.completed_at = if done { Some(Local::now()) } else { None };
                }
                true
            }
            None => false,
        }
    }

    /// Flips a task between done and not done. Returns `true` if the task exists.
    pub fn toggle_done(&mut self, id: u64) -> bool {
        match self.tasks.iter().find(|t| t.id == id) {
            Some(task) => {
                let done = !task.done;
                self.set_done(id, done)
            }
            None => false,
        }
    }

    /// Removes all finished tasks. Returns how many were removed.
    pub fn clear_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        before - self.tasks.len()
    }

    // ----- saving and loading -----

    /// Reads the list from a JSON file.
    /// - file does not exist → empty list (first run),
    /// - file exists but is not valid JSON → error.
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(e) => return Err(e),
        };

        let mut list: TaskList = serde_json::from_str(&text)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        list.repair_next_id();
        Ok(list)
    }

    /// Like `load`, but never fails: a broken file is renamed to `*.bak`
    /// and an empty list is returned together with a message for the user.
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
                    format!("Could not read {} ({e}). Starting with an empty list.", path.display())
                };
                (Self::new(), Some(message))
            }
        }
    }

    /// Writes the list to a JSON file.
    /// The data is first written to a temporary file and then renamed,
    /// so a crash in the middle of saving never leaves a half-written `tasks.json`.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let tmp = tmp_path(path);
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)
    }

    /// Makes sure `next_id` is larger than every existing id
    /// (e.g. if someone edited `tasks.json` by hand).
    fn repair_next_id(&mut self) {
        let max_id = self.tasks.iter().map(|t| t.id).max();
        if let Some(max_id) = max_id {
            self.next_id = self.next_id.max(max_id + 1);
        }
    }
}

/// `tasks.json` → `tasks.json.tmp`
fn tmp_path(path: &Path) -> PathBuf {
    with_suffix(path, "tmp")
}

/// `tasks.json` → `tasks.json.bak`
fn backup_path(path: &Path) -> PathBuf {
    with_suffix(path, "bak")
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

    /// A unique file path in the system temp folder for one test.
    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pomodoro-tests-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(backup_path(&path));
        path
    }

    #[test]
    fn add_trims_and_ignores_empty_titles() {
        let mut list = TaskList::new();
        assert_eq!(list.add("   "), None);
        let id = list.add("  Write report  ").unwrap();
        assert_eq!(list.tasks()[0].title, "Write report");
        assert_eq!(list.tasks()[0].id, id);
        assert!(!list.tasks()[0].done);
    }

    #[test]
    fn ids_are_not_reused_after_remove() {
        let mut list = TaskList::new();
        let a = list.add("a").unwrap();
        let b = list.add("b").unwrap();
        assert!(list.remove(b));
        let c = list.add("c").unwrap();
        assert_ne!(c, a);
        assert_ne!(c, b);
    }

    #[test]
    fn remove_unknown_id_does_nothing() {
        let mut list = TaskList::new();
        list.add("a");
        assert!(!list.remove(999));
        assert_eq!(list.tasks().len(), 1);
    }

    #[test]
    fn toggle_sets_and_clears_completion_time() {
        let mut list = TaskList::new();
        let id = list.add("a").unwrap();

        assert!(list.toggle_done(id));
        assert!(list.tasks()[0].done);
        assert!(list.tasks()[0].completed_at.is_some());
        assert_eq!(list.done_count(), 1);

        assert!(list.toggle_done(id));
        assert!(!list.tasks()[0].done);
        assert!(list.tasks()[0].completed_at.is_none());
        assert_eq!(list.active_count(), 1);
    }

    #[test]
    fn clear_done_removes_only_finished() {
        let mut list = TaskList::new();
        let a = list.add("a").unwrap();
        list.add("b");
        list.set_done(a, true);
        assert_eq!(list.clear_done(), 1);
        assert_eq!(list.tasks().len(), 1);
        assert_eq!(list.tasks()[0].title, "b");
    }

    #[test]
    fn save_and_load_round_trip() {
        let path = temp_file("round_trip.json");
        let mut list = TaskList::new();
        let a = list.add("a").unwrap();
        list.add("b");
        list.set_done(a, true);

        list.save(&path).unwrap();
        let loaded = TaskList::load(&path).unwrap();

        assert_eq!(loaded.tasks(), list.tasks());
        assert!(!tmp_path(&path).exists(), "temporary file should be gone");
    }

    #[test]
    fn missing_file_gives_empty_list() {
        let path = temp_file("missing.json");
        let list = TaskList::load(&path).unwrap();
        assert!(list.is_empty());
    }

    #[test]
    fn broken_file_is_an_error_and_gets_backed_up() {
        let path = temp_file("broken.json");
        fs::write(&path, "this is not json").unwrap();

        assert!(TaskList::load(&path).is_err());

        let (list, message) = TaskList::load_or_backup(&path);
        assert!(list.is_empty());
        assert!(message.is_some());
        assert!(backup_path(&path).exists());
        assert!(!path.exists());
    }

    #[test]
    fn next_id_is_repaired_after_hand_editing() {
        let path = temp_file("hand_edited.json");
        // next_id says 0, but a task with id 7 already exists.
        fs::write(
            &path,
            r#"{"next_id":0,"tasks":[{"id":7,"title":"x","done":false,"created_at":"2026-12-17T12:00:00+01:00"}]}"#,
        )
        .unwrap();

        let mut list = TaskList::load(&path).unwrap();
        let new_id = list.add("y").unwrap();
        assert_eq!(new_id, 8);
    }
}