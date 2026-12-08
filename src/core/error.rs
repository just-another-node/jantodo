use chrono::ParseError as DateParseError;
use rusqlite::Error as SqlError;
use std::fmt;
use std::io::Error as IoError;
use std::num::ParseIntError;
use uuid::Error as UuidLibError;

#[derive(Debug)]
pub enum Error {
    Db(DbError),
    Parse(ParseError),
    File(FileError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Db(error) => write!(f, "Db::{error}"),
            Error::Parse(error) => write!(f, "Parse::{error}"),
            Error::File(error) => write!(f, "File::{error}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<DbError> for Error {
    fn from(err: DbError) -> Self {
        Error::Db(err)
    }
}
impl From<ParseError> for Error {
    fn from(err: ParseError) -> Self {
        Error::Parse(err)
    }
}
impl From<FileError> for Error {
    fn from(err: FileError) -> Self {
        Error::File(err)
    }
}

#[derive(Debug)]
pub enum DbError {
    ConnectionFailed { source: SqlError },
    ExecuteFailed { source: SqlError },
    PrepareFailed { source: SqlError },
    QueryFailed { source: SqlError },
    TransactionFailed { source: SqlError },
}
impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::ConnectionFailed { source } => {
                write!(f, "ConnectionFailed -> {source}")
            }
            DbError::ExecuteFailed { source } => {
                write!(f, "ExecuteFailed -> {source}")
            }
            DbError::PrepareFailed { source } => {
                write!(f, "PrepareFailed -> {source}")
            }
            DbError::QueryFailed { source } => {
                write!(f, "QueryFailed -> {source}")
            }
            DbError::TransactionFailed { source } => {
                write!(f, "TransactionFailed -> {source}")
            }
        }
    }
}
impl std::error::Error for DbError {}

#[derive(Debug)]
pub enum ParseError {
    ParseIntFailed { source: ParseIntError },
    ParseRGBFailed { message: String },
    ParseUuidFailed { source: UuidLibError },
    ParseDateFailed { source: DateParseError },
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::ParseIntFailed { source } => {
                write!(f, "ParseIntFailed -> {source}")
            }
            ParseError::ParseRGBFailed { message } => {
                write!(f, "ParseRGBFailed -> {message}")
            }
            ParseError::ParseUuidFailed { source } => {
                write!(f, "ParseUuidFailed -> {source}")
            }
            ParseError::ParseDateFailed { source } => {
                write!(f, "ParseDateFailed -> {source}")
            }
        }
    }
}
impl std::error::Error for ParseError {}

#[derive(Debug)]
pub enum FileError {
    SysDirsError { message: String },
    MakeDirFailed { source: IoError },
    WriteFailed { source: IoError },
}
impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::SysDirsError { message } => {
                write!(f, "SysDirsError -> {message}")
            }
            FileError::MakeDirFailed { source } => {
                write!(f, "MakeDirFailed -> {source}")
            }
            FileError::WriteFailed { source } => {
                write!(f, "WriteFailed -> {source}")
            }
        }
    }
}
impl std::error::Error for FileError {}
