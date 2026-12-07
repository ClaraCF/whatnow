use crate::{app::{App, Outcome}, cli::command::ChecklistSubcommand, model::{checklist::{Checklist, ChecklistId}, error::WhatnowError}};
use anyhow::Result;

impl App {
    pub(in crate::app) fn handle_checklist(&mut self, subcommand: &ChecklistSubcommand) -> Result<Outcome> {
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
}
