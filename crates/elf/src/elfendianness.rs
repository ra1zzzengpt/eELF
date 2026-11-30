use crate::error::ELFError;
use crate::error::ErrorType::UnknownELFEndianness;
use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq)]
pub enum ELFEndianness {
    Little,
    Big,
}

impl Display for ELFEndianness {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self {
            ELFEndianness::Little => write!(f, "Little endianness"),
            ELFEndianness::Big => write!(f, "Big endianness"),
        }
    }
}

impl ELFEndianness {
    pub fn from_byte(byte: &u8) -> Result<Self, ELFError> {
        match byte {
            0x01 => Ok(ELFEndianness::Little),
            0x02 => Ok(ELFEndianness::Big),
            _ => Err(ELFError::new(
                UnknownELFEndianness,
                format!("unknown endianness byte: {byte}"),
            )),
        }
    }
}
