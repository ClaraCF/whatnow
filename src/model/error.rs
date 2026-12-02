#[derive(Debug)]
pub enum WhatnowError {
    ChecklistAlreadyExists,
    ChecklistNotFound,
    TaskAlreadyExists,
    TaskNotFound,
    IOError,
}
