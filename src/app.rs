use crate::{
    cli::{
        self,
        command::{ChecklistSubcommand, TaskSubcommand},
    },
    core::{
        checklist::{Checklist, ChecklistId},
        error::WhatnowError,
        task::{Task, UpdateTask},
    },
};
use cli::command::Command;
use tabled::{Table, settings::Style};

#[derive(Clone)]
pub struct App {
    checklists: Vec<Checklist>,
}

impl App {
    pub fn new() -> App {
        App { checklists: vec![] }
    }

    pub fn run(&mut self, cli: cli::Cli) -> Result<(), WhatnowError> {
        // Load all checklists from the disk

        match &cli.command {
            Command::Checklist { subcommand } => self.execute_checklist_command(subcommand),
            Command::Task { subcommand } => self.execute_task_command(subcommand),
        }

        // Save all checklists to the disk
    }

    fn execute_checklist_command(
        &mut self,
        subcommand: &ChecklistSubcommand,
    ) -> Result<(), WhatnowError> {
        match subcommand {
            ChecklistSubcommand::Create { name } => {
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
                if let Some(checklist) = self.checklist_by_id(*checklist_id) {
                    checklist.clone().set_name(new_name);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            ChecklistSubcommand::Delete { checklist_id } => {
                if !self.checklist_by_id(*checklist_id).is_some() {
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
                if let Some(checklist) = self.checklist_by_id(*checklist_id) {
                    checklist.add_task(Task::new(0, description, *priority, *deadline));
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::List { checklist_id } => {
                if let Some(checklist) = self.checklist_by_id(*checklist_id) {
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
                if let Some(checklist) = self.checklist_by_id(*checklist_id) {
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
            }

            TaskSubcommand::Move {
                task_id,
                checklist_id,
                new_checklist_id,
            } => {
                if let Some(checklist) = self.clone().checklist_by_id(*checklist_id)
                    && let Some(new_checklist) = self.checklist_by_id(*new_checklist_id)
                {
                    if checklist.task_by_id(*task_id).is_none() {
                        return Err(WhatnowError::TaskNotFound);
                    }
                    checklist.move_task(*task_id, new_checklist)
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Check {
                checklist_id,
                task_id,
            } => {
                if let Some(checklist) = self.clone().checklist_by_id(*checklist_id) {
                    if let Some(task) = checklist.task_by_id_mut(*task_id) {
                        task.set_complete(true);
                    } else {
                        return Err(WhatnowError::TaskNotFound);
                    }
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Uncheck {
                checklist_id,
                task_id,
            } => {
                if let Some(checklist) = self.clone().checklist_by_id(*checklist_id) {
                    if let Some(task) = checklist.task_by_id_mut(*task_id) {
                        task.set_complete(false);
                    } else {
                        return Err(WhatnowError::TaskNotFound);
                    }
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Toggle {
                checklist_id,
                task_id,
            } => {
                if let Some(checklist) = self.clone().checklist_by_id(*checklist_id) {
                    if let Some(task) = checklist.task_by_id_mut(*task_id) {
                        task.set_complete(!task.is_complete());
                    } else {
                        return Err(WhatnowError::TaskNotFound);
                    }
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }

            TaskSubcommand::Delete {
                checklist_id,
                task_id,
            } => {
                if let Some(checklist) = self.clone().checklist_by_id(*checklist_id) {
                    if checklist.task_by_id(*task_id).is_none() {
                        return Err(WhatnowError::TaskNotFound);
                    }
                    checklist.remove_task(*task_id);
                } else {
                    return Err(WhatnowError::ChecklistNotFound);
                }
            }
        }

        Ok(())
    }

    /// Returns a checklist by ID
    fn checklist_by_id(&mut self, checklist_id: ChecklistId) -> Option<&mut Checklist> {
        self.checklists
            .iter_mut()
            .find(|task| task.id() == checklist_id)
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
        self.checklists.push(checklist);
    }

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

            Some(self.checklists.remove(index))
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
