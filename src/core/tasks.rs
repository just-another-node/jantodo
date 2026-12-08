use std::collections::HashMap;

use crate::core::db;
use crate::core::error::{DbError, Error};
use crate::core::tags;
use crate::core::utils::parse;
use chrono::prelude::*;
use rusqlite;
use uuid::Uuid;

#[derive(Clone, PartialEq, Debug)]
pub struct Task {
    pub id: Uuid,
    pub content: String,
    pub project_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub tag_ids: Vec<Uuid>,
}

impl Task {
    pub fn new(content: String, project_id: Option<Uuid>, tag_ids: Vec<Uuid>) -> Self {
        Task {
            id: Uuid::new_v4(),
            content,
            project_id,
            created_at: Utc::now(),
            updated_at: None,
            completed_at: None,
            tag_ids,
        }
    }
}

pub fn init() -> Result<Vec<Task>, Error> {
    let tasks_stored: Vec<db::schema::Tasks> =
        db::select("SELECT * FROM tasks", rusqlite::params![])?;
    let task_tags_stored: Vec<db::schema::TaskTags> =
        db::select("SELECT * FROM task_tags", rusqlite::params![])?;

    let mut tags_by_task: HashMap<String, Vec<Uuid>> = HashMap::new();
    for row in task_tags_stored {
        let tag_id = parse::string_to_uuid(&row.tag_id)?;
        tags_by_task.entry(row.task_id).or_default().push(tag_id);
    }

    let tasks: Vec<Task> = tasks_stored
        .into_iter()
        .map(|task| -> Result<Task, Error> {
            let tag_ids = tags_by_task.remove(&task.id).unwrap_or_default();

            Ok(Task {
                id: parse::string_to_uuid(&task.id)?,
                content: task.content,
                project_id: parse::optional_string_to_uuid(task.project_id)?,
                created_at: parse::string_to_utc(&task.created_at)?,
                updated_at: parse::optional_string_to_utc(task.updated_at)?,
                completed_at: parse::optional_string_to_utc(task.completed_at)?,
                tag_ids,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(tasks)
}

pub fn add(content: String, project_id: Option<Uuid>, tags: Vec<tags::Tag>) -> Result<Task, Error> {
    let task = Task::new(
        content,
        project_id,
        tags.into_iter().map(|tag| tag.id).collect(),
    );

    let task_id = task.id.to_string();
    let stored_project_id = task.project_id.map(|id| id.to_string());
    let created_at = task.created_at.to_string();

    let mut connection = db::connect()?;
    let transaction = connection
        .transaction()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    transaction
        .execute(
            "INSERT INTO tasks (id, content, project_id, created_at)
         VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![task_id, task.content, stored_project_id, created_at],
        )
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    if !task.tag_ids.is_empty() {
        let mut insert_tag = transaction
            .prepare("INSERT INTO task_tags (task_id, tag_id) VALUES (?1, ?2)")
            .map_err(|err| DbError::TransactionFailed { source: err })?;

        for tag_id in &task.tag_ids {
            insert_tag
                .execute(rusqlite::params![task_id, tag_id.to_string()])
                .map_err(|err| DbError::TransactionFailed { source: err })?;
        }
    }

    transaction
        .commit()
        .map_err(|err| DbError::TransactionFailed { source: err })?;

    Ok(task)
}

pub fn update_completed(task: &mut Task, is_complete: bool) -> Result<(), Error> {
    let completed_at: Option<DateTime<Utc>> = if is_complete { Some(Utc::now()) } else { None };
    db::execute(
        "UPDATE tasks SET completed_at=?2 WHERE id=?1",
        rusqlite::params![task.id.to_string(), completed_at.map(|dt| dt.to_string())],
    )?;
    task.completed_at = completed_at;
    Ok(())
}
