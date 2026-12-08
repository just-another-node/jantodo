use crate::components::media::icon::IconType;
use crate::core::db;
use crate::core::error::Error;
use crate::core::utils::parse;
use chrono::prelude::*;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub icon: IconType,
    pub created_at: DateTime<Utc>,
    pub starred: bool,
}
impl Project {
    pub fn init(name: &str, starred: bool) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            icon: IconType::Project,
            created_at: Utc::now(),
            starred,
        }
    }
}

pub fn init() -> Result<Vec<Project>, Error> {
    let projects_stored: Vec<db::schema::Projects> = db::select(
        "SELECT id, name, icon, created_at, starred FROM projects",
        rusqlite::params![],
    )?;

    projects_stored
        .into_iter()
        .map(|project| {
            Ok(Project {
                id: parse::string_to_uuid(&project.id)?,
                name: project.name,
                icon: IconType::from_string(project.icon),
                created_at: parse::string_to_utc(&project.created_at)?,
                starred: project.starred,
            })
        })
        .collect()
}

pub fn add(name: &str, quantity: usize) -> Result<Project, Error> {
    let project = Project::init(name, quantity < 5);

    db::execute(
        "INSERT INTO projects (id, name, icon, created_at, starred) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            project.id.to_string(),
            project.name,
            project.icon.as_str(),
            project.created_at,
            project.starred
        ],
    )?;

    Ok(project)
}

pub fn toggle_starred(project: &Project) -> Result<Project, Error> {
    let starred = !project.starred;
    db::execute(
        "UPDATE projects SET starred=?2 WHERE id=?1",
        rusqlite::params![project.id.to_string(), starred],
    )?;
    Ok(Project {
        starred,
        ..project.to_owned()
    })
}

pub fn update_icon(project: &Project, icon: &IconType) -> Result<Project, Error> {
    db::execute(
        "UPDATE projects SET icon=?2 WHERE id=?1",
        rusqlite::params![project.id.to_string(), icon.as_str()],
    )?;
    Ok(Project {
        icon: *icon,
        ..project.to_owned()
    })
}

pub fn update_name(project: &Project, name: &str) -> Result<Project, Error> {
    db::execute(
        "UPDATE projects SET name=?2 WHERE id=?1",
        rusqlite::params![project.id.to_string(), name],
    )?;
    Ok(Project {
        name: name.into(),
        ..project.to_owned()
    })
}

pub fn validate(name: &str, names: &[String]) -> Result<(), String> {
    if name.chars().take(3).count() < 3 {
        return Err("A project name must be at least 3 characters long".into());
    }

    const SEPARATORS: &[char] = &['.', '_', '-', ' '];

    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || SEPARATORS.contains(&c))
    {
        return Err("Use only letters, numbers, spaces, periods, underscores, or hyphens.".into());
    }

    if name.starts_with(SEPARATORS) || name.ends_with(SEPARATORS) {
        return Err("A project name must start and end with a letter or number".into());
    }

    if names.iter().any(|existing| existing == name) {
        return Err(format!("A project named '{name}' already exists."));
    }

    Ok(())
}

pub fn delete_and_move_tasks(project: &Project) -> Result<(), Error> {
    let id = project.id.to_string();
    let params = rusqlite::params![id];
    db::execute_transaction(&[
        (
            "UPDATE tasks SET project_id = NULL WHERE project_id = ?1",
            params,
        ),
        ("DELETE FROM projects WHERE id=?1", params),
    ])
}

pub fn delete_and_remove_tasks(project: &Project) -> Result<(), Error> {
    let id = project.id.to_string();
    let params = rusqlite::params![id];
    db::execute_transaction(&[
        (
            "DELETE FROM task_tags
             WHERE task_id IN (SELECT id FROM tasks WHERE project_id = ?1)",
            params,
        ),
        ("DELETE FROM tasks WHERE project_id = ?1", params),
        ("DELETE FROM projects WHERE id=?1", params),
    ])
}
