use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum ErrorType {
    CantOpenFile,
    ArgumentsError,
    ReadFailed,
    NotELFFile,
    UnknownELFClass,
    UnknownELFEndianness,
    UnknownELFType,
    UnsupportedBinaryFormat,
    CannotFindStrtab,
    NetworkError,
    StorageError,
}

#[derive(Debug)]
pub struct ELFError {
    error_type: ErrorType,
    message: String,
}

impl ELFError {
    pub fn new(error_type: ErrorType, message: String) -> Self {
        ELFError {
            error_type,
            message,
        }
    }
}

impl std::error::Error for ELFError {}

impl Display for ELFError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.error_type, self.message)
    }
}
