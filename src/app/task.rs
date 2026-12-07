use crate::{app::{App, Outcome}, cli::command::{ChecklistSubcommand, TaskSubcommand}, model::{checklist::{Checklist, ChecklistId}, error::WhatnowError, task::{Task, UpdateTask}}};
use anyhow::Result;

impl App {
    pub(super) fn handle_task(&mut self, subcommand: &TaskSubcommand) -> Result<Outcome, WhatnowError> {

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
}
