use crate::core::error::{Error, FileError};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use sysdirs;

pub fn get_data_local_dir() -> Result<PathBuf, Error> {
    match sysdirs::data_local_dir() {
        Some(path) => Ok(path),
        None => Err(FileError::SysDirsError {
            message: "Failed to get data local dir.".into(),
        }
        .into()),
    }
}

pub fn get_data_path() -> Result<PathBuf, Error> {
    let root = get_data_local_dir()?;
    if cfg!(debug_assertions) {
        Ok(root.join("jantodo-dev/"))
    } else {
        Ok(root.join("jantodo/"))
    }
}

pub fn make_dir(path: &Path) -> Result<PathBuf, Error> {
    match fs::create_dir_all(&path) {
        Ok(()) => Ok(path.to_path_buf()),
        Err(err) => {
            if err.kind() == ErrorKind::AlreadyExists {
                Ok(path.to_path_buf())
            } else {
                Err(FileError::MakeDirFailed { source: err }.into())
            }
        }
    }
}

pub fn append(path: &Path, content: &str, add_new_line: bool) -> Result<(), Error> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|err| FileError::WriteFailed { source: err })?;

    let entry = if add_new_line {
        format!("\n{content}")
    } else {
        content.into()
    };

    file.write_all(entry.as_bytes())
        .map_err(|err| FileError::WriteFailed { source: err }.into())
}
