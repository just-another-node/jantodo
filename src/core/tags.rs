use crate::core::db;
use crate::core::error::{DbError, Error};
use crate::core::settings::colours::RGB;
use crate::core::utils::parse;
use chrono::prelude::*;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
    pub colour: RGB,
    pub created_at: DateTime<Utc>,
    pub starred: bool,
}
impl Tag {
    pub fn init(name: &str, starred: bool) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            colour: RGB(255, 255, 255),
            created_at: Utc::now(),
            starred,
        }
    }
}

pub fn init() -> Result<Vec<Tag>, Error> {
    let tags_stored: Vec<db::schema::Tags> = db::select(
        "SELECT id, name, colour, created_at, starred FROM tags",
        rusqlite::params![],
    )?;
    tags_stored
        .into_iter()
        .map(|tag| {
            Ok(Tag {
                id: parse::string_to_uuid(&tag.id)?,
                name: tag.name,
                colour: RGB::from_str(&tag.colour)?,
                created_at: parse::string_to_utc(&tag.created_at)?,
                starred: tag.starred,
            })
        })
        .collect()
}

pub fn add(name: &str, quantity: usize) -> Result<Tag, Error> {
    let tag = Tag::init(name, quantity < 5);
    db::execute(
        "INSERT INTO tags (id, name, colour, created_at, starred) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            tag.id.to_string(),
            tag.name,
            tag.colour.as_stored_string(),
            tag.created_at,
            tag.starred
        ],
    )?;
    Ok(tag)
}

pub fn toggle_starred(tag: &Tag) -> Result<Tag, Error> {
    let starred = !tag.starred;
    db::execute(
        "UPDATE tags SET starred=?2 WHERE id=?1",
        rusqlite::params![tag.id.to_string(), starred],
    )?;
    Ok(Tag {
        starred,
        ..tag.to_owned()
    })
}

pub fn update_colour(tag: &Tag, colour: &RGB) -> Result<Tag, Error> {
    db::execute(
        "UPDATE tags SET colour=?2 WHERE id=?1",
        rusqlite::params![tag.id.to_string(), colour.as_stored_string()],
    )?;
    Ok(Tag {
        colour: *colour,
        ..tag.to_owned()
    })
}

pub fn update_name(tag: &Tag, name: &str) -> Result<Tag, Error> {
    db::execute(
        "UPDATE tags SET name=?2 WHERE id=?1",
        rusqlite::params![tag.id.to_string(), name],
    )?;
    Ok(Tag {
        name: name.to_string(),
        ..tag.to_owned()
    })
}

pub fn validate(name: &str, names: &[String]) -> Result<(), String> {
    if name.chars().take(3).count() < 3 {
        return Err("A tag name must be at least 3 characters long".into());
    }

    const SEPARATORS: &[char] = &['.', '_', '-'];

    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || SEPARATORS.contains(&c))
    {
        return Err("Use only letters, numbers, periods, underscores, or hyphens.".into());
    }

    if name.starts_with(SEPARATORS) || name.ends_with(SEPARATORS) {
        return Err("A tag name must start and end with a letter or number".into());
    }

    if names.iter().any(|existing| existing == name) {
        return Err(format!("A tag named '{name}' already exists."));
    }

    Ok(())
}

pub fn delete_and_remove_tags(tag: &Tag) -> Result<(), Error> {
    let id = tag.id.to_string();
    let params = rusqlite::params![id];
    db::execute_transaction(&[
        ("DELETE FROM task_tags WHERE tag_id=?1", params),
        ("DELETE FROM tags WHERE id=?1", params),
    ])
}

pub fn delete_and_remove_tasks(tag: &Tag) -> Result<(), Error> {
    let tasks: Vec<db::schema::TaskTags> = db::select(
        "SELECT * FROM task_tags WHERE tag_id = ?1",
        rusqlite::params![tag.id.to_string()],
    )?;

    let mut connection = db::connect()?;
    let transaction = connection
        .transaction()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    {
        let mut task_tags_query = transaction
            .prepare("DELETE FROM task_tags WHERE task_id = ?1")
            .map_err(|err| DbError::TransactionFailed { source: err })?;
        let mut tasks_query = transaction
            .prepare("DELETE FROM tasks WHERE id = ?1")
            .map_err(|err| DbError::TransactionFailed { source: err })?;

        for task in tasks {
            task_tags_query
                .execute(rusqlite::params![task.task_id])
                .map_err(|err| DbError::TransactionFailed { source: err })?;
            tasks_query
                .execute(rusqlite::params![task.task_id])
                .map_err(|err| DbError::TransactionFailed { source: err })?;
        }
    }

    transaction
        .execute(
            "DELETE FROM tags WHERE id=?1",
            rusqlite::params![tag.id.to_string()],
        )
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    transaction
        .commit()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    Ok(())
}
