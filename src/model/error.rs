#[derive(Debug)]
pub enum WhatnowError {
    ChecklistAlreadyExists,
    ChecklistNotFound,
    ChecklistsAreTheSame,
    TaskAlreadyExists,
    TaskNotFound,
    IOError,
}
