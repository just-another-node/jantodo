use rusqlite::Row;

pub trait FromRow: Sized {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self>;
}

#[derive(PartialEq, Clone)]
pub struct Settings {
    pub key: String,
    pub value: String,
}
impl FromRow for Settings {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            key: row.get("key")?,
            value: row.get("value")?,
        })
    }
}

#[derive(PartialEq, Clone)]
pub struct Projects {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub created_at: String,
    pub starred: bool,
}
impl FromRow for Projects {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            icon: row.get("icon")?,
            created_at: row.get("created_at")?,
            starred: row.get("starred")?,
        })
    }
}

#[derive(PartialEq, Clone)]
pub struct Tags {
    pub id: String,
    pub name: String,
    pub colour: String,
    pub created_at: String,
    pub starred: bool,
}

impl FromRow for Tags {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            colour: row.get("colour")?,
            created_at: row.get("created_at")?,
            starred: row.get("starred")?,
        })
    }
}

#[derive(PartialEq, Clone)]
pub struct Tasks {
    pub id: String,
    pub content: String,
    pub project_id: Option<String>,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub completed_at: Option<String>,
}

impl FromRow for Tasks {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            content: row.get("content")?,
            project_id: row.get("project_id")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
            completed_at: row.get("completed_at")?,
        })
    }
}

#[derive(PartialEq, Clone)]
pub struct TaskTags {
    pub task_id: String,
    pub tag_id: String,
}

impl FromRow for TaskTags {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            task_id: row.get("task_id")?,
            tag_id: row.get("tag_id")?,
        })
    }
}
