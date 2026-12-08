use crate::core::error::{DbError, Error};
use crate::core::files;
use rusqlite::{Connection, Params, Result, ToSql};
use std::path::PathBuf;

pub mod schema;

fn get_db_path() -> Result<PathBuf, Error> {
    files::make_dir(&files::get_data_path()?.to_path_buf())
}

pub fn connect() -> Result<Connection, Error> {
    let path = get_db_path()?;
    let connection = Connection::open(path.join("jantodo.db"))
        .map_err(|err| DbError::ConnectionFailed { source: err })?;

    connection
        .execute("PRAGMA foreign_keys = ON", ())
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    Ok(connection)
}

pub fn init() -> Result<(), Error> {
    let mut connection = connect()?;

    let transaction = connection
        .transaction()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    transaction
        .execute(
            "CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY NOT NULL, 
        value TEXT NOT NULL
    )",
            (),
        )
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    transaction
        .execute(
            "CREATE TABLE IF NOT EXISTS projects (
        id TEXT PRIMARY KEY NOT NULL, 
        name TEXT NOT NULL UNIQUE,
        icon TEXT NOT NULL,
        starred BOOL NOT NULL,
        created_at TEXT NOT NULL
    )",
            (),
        )
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    transaction
        .execute(
            "CREATE TABLE IF NOT EXISTS tags (
        id TEXT PRIMARY KEY NOT NULL, 
        name TEXT NOT NULL UNIQUE,
        colour TEXT NOT NULL,
        starred BOOL NOT NULL,
        created_at TEXT NOT NULL
    )",
            (),
        )
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    transaction
        .execute(
            "CREATE TABLE IF NOT EXISTS tasks (
        id TEXT PRIMARY KEY NOT NULL,
        content TEXT NOT NULL,
        project_id TEXT REFERENCES projects(id),
        created_at TEXT NOT NULL,
        updated_at TEXT,
        completed_at TEXT
    )",
            (),
        )
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    transaction
        .execute(
            "CREATE TABLE IF NOT EXISTS task_tags(
        task_id TEXT NOT NULL REFERENCES tasks(id),
        tag_id TEXT NOT NULL REFERENCES tags(id),
        PRIMARY KEY (task_id, tag_id)
    )",
            (),
        )
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    transaction
        .execute(
            "CREATE INDEX IF NOT EXISTS idx_tasks_project_id ON tasks(project_id)",
            (),
        )
        .map_err(|err| DbError::ExecuteFailed { source: err })?;
    transaction
        .execute(
            "CREATE INDEX IF NOT EXISTS idx_task_tags_tag_id ON task_tags(tag_id)",
            (),
        )
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    transaction
        .commit()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    Ok(())
}

pub fn select<T: schema::FromRow, P: Params>(sql: &str, params: P) -> Result<Vec<T>, Error> {
    let connection = connect()?;

    let mut statement = connection
        .prepare(sql)
        .map_err(|err| DbError::PrepareFailed { source: err })?;

    let rows = statement
        .query_map(params, T::from_row)
        .map_err(|err| DbError::QueryFailed { source: err })?;

    rows.collect::<rusqlite::Result<Vec<T>>>()
        .map_err(|err| DbError::QueryFailed { source: err }.into())
}

pub fn execute<P: Params>(sql: &str, params: P) -> Result<(), Error> {
    let connection = connect()?;

    connection
        .execute(sql, params)
        .map_err(|err| DbError::ExecuteFailed { source: err })?;

    Ok(())
}

pub fn execute_transaction(statements: &[(&str, &[&dyn ToSql])]) -> Result<(), Error> {
    let mut connection = connect()?;

    let transaction = connection
        .transaction()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    for &(sql, params) in statements {
        transaction
            .execute(sql, params)
            .map_err(|err| DbError::ExecuteFailed { source: err })?;
    }

    transaction
        .commit()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    Ok(())
}
