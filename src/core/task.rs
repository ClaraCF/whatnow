use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use tabled::{Tabled, derive::display};

use crate::core::error::WhatnowError;

pub type TaskId = u32;
pub type Priority = u32;

#[derive(Serialize, Deserialize, Clone, Debug, Tabled)]
pub struct Task {
    #[tabled(rename = "ID")]
    #[serde(skip)]
    id: TaskId,

    #[tabled(rename = "Description")]
    description: String,

    #[tabled(rename = "Priority")]
    priority: Priority,

    #[tabled(rename = "Deadline", display("display::option", "N/A"))]
    deadline: Option<NaiveDate>,

    #[tabled(skip)]
    complete: bool,
}

#[derive(Debug, Clone)]
pub struct UpdateTask {
    pub description: Option<String>,
    pub priority: Option<u32>,
    pub deadline: Option<NaiveDate>,
    pub complete: Option<bool>,
}

// Builders
impl Task {
    /// Create a new Task
    pub fn new(
        id: TaskId,
        description: &str,
        priority: Option<u32>,
        deadline: Option<NaiveDate>,
    ) -> Task {
        Task {
            id,
            description: String::from(description),
            priority: priority.unwrap_or(0),
            complete: false,
            deadline,
        }
    }
}

impl From<&Task> for Task {
    fn from(task: &Task) -> Task {
        Task {
            id: task.id,
            description: String::from(&task.description),
            priority: task.priority,
            complete: task.complete,
            deadline: task.deadline,
        }
    }
}

// Getters
impl Task {
    /// Returns the ID of the task
    pub fn id(&self) -> TaskId {
        self.id
    }

    /// Returns the raw description of the task
    pub fn description(&self) -> String {
        String::from(&self.description)
    }

    /// Returns a string with a [ ] / [X] completion indicator of the task, followed by its description
    pub fn description_formatted(&self) -> String {
        String::from(if self.complete { "[X]" } else { "[ ]" }) + &self.description
    }

    /// Returns the priority of the task
    pub fn priority(&self) -> Priority {
        self.priority
    }

    /// Returns the deadline of the task, if any
    pub fn deadline(&self) -> Option<NaiveDate> {
        self.deadline
    }

    /// Returns true if the task is marked as complete, false otherwise
    pub fn is_complete(&self) -> bool {
        self.complete
    }
}

// Setters
impl Task {
    /// Sets the task's id. Doesn't check for collitions with other Task objects.
    pub fn set_id(&mut self, id: TaskId) {
        self.id = id;
    }

    /// Sets the task's description
    pub fn set_description(&mut self, description: &str) {
        self.description = String::from(description);
    }

    /// Sets the task's priority
    pub fn set_priority(&mut self, priority: Priority) {
        self.priority = priority;
    }

    /// Sets the task's deadline
    pub fn set_deadline(&mut self, deadline: Option<NaiveDate>) {
        self.deadline = deadline;
    }

    /// Sets the task's completion status
    pub fn set_complete(&mut self, complete: bool) {
        self.complete = complete;
    }

    /// Updates the whole task from a command object
    pub fn update(&mut self, patch: UpdateTask) {
        if let Some(description) = patch.description {
            self.set_description(&description);
        }

        if let Some(priority) = patch.priority {
            self.set_priority(priority);
        }

        self.set_deadline(patch.deadline);

        if let Some(complete) = patch.complete {
            self.set_complete(complete);
        }
    }
}
