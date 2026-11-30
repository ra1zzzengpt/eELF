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
pub struct DeepseekError {
    error_type: ErrorType,
    message: String,
}

impl DeepseekError {
    pub fn new(error_type: ErrorType, message: String) -> Self {
        DeepseekError {
            error_type,
            message,
        }
    }
}

impl std::error::Error for DeepseekError {}

impl Display for DeepseekError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.error_type, self.message)
    }
}
