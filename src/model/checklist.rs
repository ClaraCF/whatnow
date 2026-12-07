use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};
use tabled::{
    Table, Tabled,
    settings::{Alignment, Color, Modify, Panel, Style, object::Rows, themes::BorderCorrection},
};

use crate::{model::task::TaskId, utils};

use super::task::Task;

pub type ChecklistId = u32;

#[derive(Serialize, Deserialize, Clone, Debug, Tabled)]
pub struct Checklist {
    #[serde(skip)]
    id: ChecklistId,

    name: String,

    #[tabled(skip)]
    tasks: Vec<Task>,
}

pub struct UpdateChecklist {
    pub name: Option<String>,
}

pub struct ChecklistStore {
    data_dir: PathBuf,
}

impl ChecklistStore {
    pub fn new(data_dir: impl Into<PathBuf>) -> ChecklistStore {
        ChecklistStore {
            data_dir: data_dir.into(),
        }
    }

    /// Returns all checklists on the disk
    pub fn load_all(&self) -> Vec<Checklist> {
        let mut checklists: Vec<Checklist> = vec![];

        if let Ok(files) = utils::list_files(&self.data_dir) {
            for (id, file) in files.iter().enumerate() {
                if let Ok(mut checklist) = self.load(file) {
                    checklist.set_id(id as ChecklistId);
                    checklists.push(checklist);
                }
            }
        }

        checklists
    }

    /// Returns a checklist read from disk
    pub fn load(&self, path: &PathBuf) -> Result<Checklist> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("Failed to read from {}", path.display()))?;

        let mut checklist: Checklist = serde_json::from_str(&raw)
            .with_context(|| "failed to deserialize Checklist from JSON")?;

        let tasks: Vec<Task> = checklist.tasks.clone();
        checklist.tasks = vec![];

        for task in tasks.iter() {
            checklist.add_task(task.clone());
        }

        Ok(checklist)
    }

    /// Writes the checklist to dir_path/hex(name).json
    pub fn save(&self, checklist: &Checklist) -> Result<()> {
        let path = self.file_path(&checklist.name);

        let json = serde_json::to_string_pretty(checklist)
            .with_context(|| "Failed to serialize Checklist to JSON")?;

        fs::write(&path, json).with_context(|| format!("Failed to write to {}", path.display()))?;

        Ok(())
    }

    /// Removes the checklist from dir_path/hex(name).json
    pub fn remove(&self, checklist: &Checklist) -> io::Result<()> {
        let path = self.file_path(&checklist.name);

        let _ =
            fs::remove_file(&path).with_context(|| format!("Failed to remove {}", path.display()));

        Ok(())
    }

    fn file_path(&self, name: &str) -> PathBuf {
        self.data_dir.join(format!("{}.json", hex::encode(name)))
    }
}

impl Checklist {
    /// Create a new checklist
    pub fn new(id: ChecklistId, name: &str) -> Checklist {
        Checklist {
            id,
            name: String::from(name),
            tasks: vec![],
        }
    }
}

// Getters
impl Checklist {
    /// Returns the ID of the checklist
    pub fn id(&self) -> ChecklistId {
        self.id
    }

    /// Returns the raw name of the checklist
    pub fn name(&self) -> String {
        self.name.clone()
    }

    /// Returns the nested vector of tasks in the checklist (read-only)
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    /// Returns a task by ID
    pub fn task_by_id(&self, id: TaskId) -> Option<&Task> {
        self.tasks.iter().find(|&task| task.id() == id)
    }

    /// Returns a mutable task by ID
    pub fn task_by_id_mut(&mut self, id: TaskId) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|task| task.id() == id)
    }
}

// Setters
impl Checklist {
    /// Sets the ID of the checklist
    pub fn set_id(&mut self, id: ChecklistId) {
        self.id = id;
    }

    /// Sets the name of the checklist
    pub fn set_name(&mut self, name: &str) {
        self.name = String::from(name);
    }

    /// Updates the whole checklist from a command object
    pub fn update(&mut self, patch: UpdateChecklist) {
        if let Some(name) = patch.name {
            self.set_name(&name);
        }
    }
}

impl Checklist {
    /// Returns the ID for the next task of the checklist
    fn generate_id(&self) -> TaskId {
        if let Some(biggest_id) = self.tasks.iter().max_by_key(|&task| task.id()) {
            biggest_id.id() + 1
        } else {
            0
        }
    }

    /// Adds a task to the checklist, assinging it a valid ID
    pub fn add_task(&mut self, mut task: Task) {
        task.set_id(self.generate_id());
        self.tasks.push(task);
    }

    /// Removes a task from the checklist, then returns it. Reindexes the IDs of the remaining tasks
    pub fn remove_task(&mut self, task_id: TaskId) -> Option<Task> {
        if let Some(index) = self.tasks.iter().position(|task| task.id() == task_id) {
            for i in index + 1..self.tasks.len() {
                let task_id = self.tasks[i].id();
                self.tasks[i].set_id(task_id - 1);
            }

            Some(self.tasks.remove(index))
        } else {
            None
        }
    }

    /// Moves a task to a different Checklist
    pub fn move_task(&mut self, task_id: TaskId, new_checklist: &mut Checklist) {
        if let Some(task) = self.remove_task(task_id) {
            new_checklist.add_task(task);
        }
    }

    /// Prints a table with the tasks in the Checklist
    pub fn print_checklist(&self) {
        let mut incomplete_tasks: Vec<Task> = vec![];
        let mut complete_tasks: Vec<Task> = vec![];

        for task in self.tasks.iter() {
            if task.is_complete() {
                let mut task = Task::from(task);
                task.set_description(&(String::from("[X] ") + &task.description()));
                complete_tasks.push(task);
            } else {
                let mut task = Task::from(task);
                task.set_description(&(String::from("[ ] ") + &task.description()));
                incomplete_tasks.push(task);
            }
        }

        // Put the completed tasks at the end of the list
        let mut table = Table::new([incomplete_tasks.clone(), complete_tasks].concat());

        table
            .with(Style::sharp())
            .with(Panel::header(&self.name))
            .with(Modify::new(Rows::first()).with(Alignment::center()))
            .with(BorderCorrection::span());

        for idx in incomplete_tasks.len() + 2..table.count_rows() {
            table.with(Modify::new((idx, 1)).with(Color::STRIKETHROUGH));
        }

        println!("{}", table);
    }
}

impl AsMut<Checklist> for Checklist {
    fn as_mut(&mut self) -> &mut Checklist {
        self
    }
}
