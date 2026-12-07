use std::path::PathBuf;

use crate::{
    cli::{
        self,
        command::{ChecklistSubcommand, TaskSubcommand},
    },
    model::{
        checklist::{Checklist, ChecklistId, ChecklistStore},
        error::WhatnowError,
        task::{Task, UpdateTask},
    },
};
use cli::command::Command;
use tabled::{Table, settings::Style};
use anyhow::Result;

mod checklist;
mod task;

enum Outcome {
    Unchanged,
    Changed(Vec<ChecklistId>),
}

pub struct App {
    //config_home: PathBuf,
    //data_home: PathBuf,
    checklists: Vec<Checklist>,
    checklist_store: ChecklistStore,
}

impl App {
    pub fn new(config_home: PathBuf, data_home: PathBuf) -> App {
        App {
            //config_home,
            checklists: vec![],
            checklist_store: ChecklistStore::new(&data_home),
        }
    }

    pub fn run(&mut self, cli: cli::Cli) -> Result<()> {
        // Load all checklists from the disk
        self.checklists = self.checklist_store.load_all();

        let outcome = match &cli.command {
            Command::Checklist { subcommand } => self.handle_checklist(subcommand),
            Command::Task { subcommand } => self.handle_task(subcommand),
        }?;

        if let Outcome::Changed(ids) = outcome {
            for id in ids {
                if let Some(checklist) = self.checklists.iter().find(|c| c.id() == id) {
                    self.checklist_store.save(checklist)?;
                }
            }
        }

        Ok(())
    }

    /// Returns a checklist by ID
    fn checklist_by_id(
        &mut self,
        checklist_id: ChecklistId,
    ) -> Result<&mut Checklist, WhatnowError> {
        self.checklists
            .iter_mut()
            .find(|task| task.id() == checklist_id)
            .ok_or(WhatnowError::ChecklistNotFound)
    }

    /// Returns a checklist by name
    fn checklist_by_name(
        &mut self,
        name: &str,
    ) -> Result<&mut Checklist, WhatnowError> {
        self.checklists
            .iter_mut()
            .find(|task| task.name() == name)
            .ok_or(WhatnowError::ChecklistNotFound)
    }

    /// Returns the ID for the next checklist
    fn generate_id(&self) -> ChecklistId {
        if let Some(biggest_id) = self
            .checklists
            .iter()
            .max_by_key(|&checklist| checklist.id())
        {
            biggest_id.id() + 1
        } else {
            0
        }
    }

    /// Adds a checklist, assinging it a valid ID
    fn add_checklist(&mut self, mut checklist: Checklist) {
        checklist.set_id(self.generate_id());

        // Save it to the disk
        let _ = self.checklist_store.save(&checklist);

        self.checklists.push(checklist);
    }

    // TODO: Probably error handle this with a Result instead of an Option
    // When I do, remember to change all calls to this method
    /// Removes a checklist, then returns it. Reindexes the IDs of the remaining checklists
    fn remove_checklist(&mut self, checklist_id: ChecklistId) -> Option<Checklist> {
        if let Some(index) = self
            .checklists
            .iter()
            .position(|checklist| checklist.id() == checklist_id)
        {
            for i in index + 1..self.checklists.len() {
                let checklist_id = self.checklists[i].id();
                self.checklists[i].set_id(checklist_id - 1);
            }

            let removed: Checklist = self.checklists.remove(index);
            if self.checklist_store.remove(&removed).is_ok() {

                // Remove it from the disk, too
                let _ = self.checklist_store.remove(&removed);

                Some(removed)
            } else {
                None
            }
        } else {
            None
        }
    }

    fn print_checklists(&self) {
        let mut table = Table::new(&self.checklists);
        table.with(Style::sharp());
        println!("{}", table);
    }
}


