use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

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




}
