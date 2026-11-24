#[derive(Debug)]
pub enum Error {
    UndefinedBehaviour,
    VariableNotDefined,
    VariableAlreadyUsed,
    InvalidPhase
}