pub mod db;
pub mod error;
pub mod files;
pub mod projects;
pub mod settings;
pub mod tags;
pub mod tasks;
pub mod utils;

#[derive(Clone, PartialEq)]
pub struct InitOk {
    pub settings: settings::Settings,
    pub projects: Vec<projects::Project>,
    pub tags: Vec<tags::Tag>,
    pub tasks: Vec<tasks::Task>,
}

pub fn init() -> Result<InitOk, error::Error> {
    db::init()?;
    let settings = settings::Settings::init()?;
    let projects = projects::init()?;
    let tags = tags::init()?;
    let tasks = tasks::init()?;
    Ok(InitOk {
        settings,
        projects,
        tags,
        tasks,
    })
}
