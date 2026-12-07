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

    pub fn run(&mut self, cli: cli::Cli) -> Result<(), WhatnowError> {
        // Load all checklists from the disk
        self.checklists = self.checklist_store.load_all();

        match &cli.command {
            Command::Checklist { subcommand } => self.execute_checklist_command(subcommand),
            Command::Task { subcommand } => self.execute_task_command(subcommand),
        }?;

        Ok(())
    }

    fn execute_checklist_command(
        &mut self,
        subcommand: &ChecklistSubcommand,
    ) -> Result<(), WhatnowError> {
        match subcommand {
            ChecklistSubcommand::Create { name } => {
                // TODO: Implement a checklist_exists() method
                if !self.checklist_by_name(name).is_err() {
                    return Err(WhatnowError::ChecklistAlreadyExists);
                }

                self.add_checklist(Checklist::new(0, name));
            }

            ChecklistSubcommand::List => {
                if self.checklists.is_empty() {
                    println!(
                        "There are no checklists. To create one, try `whatnow help checklist create`."
                    );
                } else {
                    self.print_checklists();
                }
            }

            ChecklistSubcommand::Rename {
                checklist_id,
                new_name,
            } => {
                // TODO: Implement a checklist_exists() method
                if !self.checklist_by_name(new_name).is_err() {
                    return Err(WhatnowError::ChecklistAlreadyExists);
                }

                // TODO: Implement a non-trash solution
                // Could be done by calling the already existing
                // ChecklistSubcommand::Create and Delete arms
                let id: ChecklistId;
                let name: String;

                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    id = checklist.id();
                    name = checklist.name();
                    checklist.set_name(new_name);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // Remove the precious one from the disk
                let _ = self.checklist_store.remove(&Checklist::new(id, &name));

                // Add the new one to the disk
                let _ = self.checklist_store.save(&Checklist::new(id, new_name));
                }

            ChecklistSubcommand::Delete { checklist_id } => {
                // TODO: Implement a checklist_exists() method
                if self.checklist_by_id(*checklist_id).is_err() {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                self.remove_checklist(*checklist_id);
            }
        }

        Ok(())
    }

    fn execute_task_command(&mut self, subcommand: &TaskSubcommand) -> Result<(), WhatnowError> {
        match subcommand {
            TaskSubcommand::Add {
                checklist_id,
                description,
                priority,
                deadline,
            } => {
                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    checklist.add_task(Task::new(0, description, *priority, *deadline));
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::List { checklist_id } => {
                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    checklist.print_checklist();
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Edit {
                checklist_id,
                task_id,
                description,
                priority,
                deadline,
            } => {
                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    if let Some(task) = checklist.task_by_id_mut(*task_id) {
                        let patch = UpdateTask {
                            description: description.clone(),
                            priority: *priority,
                            deadline: *deadline,
                            complete: Some(task.is_complete()),
                        };
                        task.update(patch);
                    } else {
                        return Err(WhatnowError::TaskNotFound);
                    }
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Move {
                task_id,
                checklist_id,
                new_checklist_id,
            } => {
                if *checklist_id == *new_checklist_id {
                    return Err(WhatnowError::ChecklistsAreTheSame);
                }

                let task = self.checklist_by_id(*checklist_id)?
                    .remove_task(*task_id)
                    .ok_or(WhatnowError::TaskNotFound)?;

                self.checklist_by_id(*new_checklist_id)?.add_task(task);

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*new_checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }


            TaskSubcommand::Check {
                checklist_id,
                task_id,
            } => {
                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    if let Some(task) = checklist.task_by_id_mut(*task_id) {
                        task.set_complete(true);
                    } else {
                        return Err(WhatnowError::TaskNotFound);
                    }
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Uncheck {
                checklist_id,
                task_id,
            } => {
                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    if let Some(task) = checklist.task_by_id_mut(*task_id) {
                        task.set_complete(false);
                    } else {
                        return Err(WhatnowError::TaskNotFound);
                    }
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Toggle {
                checklist_id,
                task_id,
            } => {
                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    if let Some(task) = checklist.task_by_id_mut(*task_id) {
                        task.set_complete(!task.is_complete());
                    } else {
                        return Err(WhatnowError::TaskNotFound);
                    }
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Delete {
                checklist_id,
                task_id,
            } => {
                if let Ok(checklist) = self.checklist_by_id(*checklist_id) {
                    if checklist.task_by_id(*task_id).is_none() {
                        return Err(WhatnowError::TaskNotFound);
                    }
                    checklist.remove_task(*task_id);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }

                // TODO: I will kill myself
                if let Ok(checklist) = self.checklist_by_id(*checklist_id).cloned() {
                    // Save changes to the disk
                    let _ = self.checklist_store.save(&checklist);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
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


