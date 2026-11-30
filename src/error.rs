use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum Error {
    Elf(elf::ELFError),
    Deepseek(deepseek::DeepseekError),
    Io(std::io::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Elf(error) => write!(f, "{error}"),
            Error::Deepseek(error) => write!(f, "{error}"),
            Error::Io(error) => write!(f, "{error}"),
        }
    }
}

impl From<elf::ELFError> for Error {
    fn from(error: elf::ELFError) -> Self {
        Error::Elf(error)
    }
}

impl From<deepseek::DeepseekError> for Error {
    fn from(error: deepseek::DeepseekError) -> Self {
        Error::Deepseek(error)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Error::Io(error)
    }
}
