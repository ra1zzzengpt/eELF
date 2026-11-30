use crate::error::Error;
use std::io::{Read, Write};
use std::path::PathBuf;

pub fn token_path() -> Result<PathBuf, Error> {
    let path = PathBuf::from(std::env::var_os("HOME").unwrap()).join(".config/eelf/eelf-token.txt");
    Ok(path)
}

pub fn save_token(path: PathBuf, token: String) -> Result<(), Error> {
    std::fs::create_dir_all(path.parent().expect("token path has a parent"))?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    let mut file = options.open(path)?;
    file.write_all(token.as_bytes())?;
    Ok(())
}

pub fn load_token(path: PathBuf) -> Result<String, Error> {
    let mut file = std::fs::File::open(path)?;
    let mut token = String::new();
    file.read_to_string(&mut token)?;
    Ok(token)
}
