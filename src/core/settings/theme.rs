use crate::core::db;
use crate::core::error::Error;
use crate::core::settings::settings_keys;

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum Theme {
    Light,
    Dark,
}
pub const DEFAULT_THEME: Theme = Theme::Light;
impl Theme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
    pub fn from_str(value: &str) -> Theme {
        match value {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            _ => DEFAULT_THEME,
        }
    }
}

pub fn save_theme(theme: Theme) -> Result<(), Error> {
    db::execute(
        "UPDATE settings SET value=?2 WHERE key=?1",
        rusqlite::params![settings_keys::THEME, theme.as_str()],
    )
}
