pub mod colours;
pub mod theme;

use crate::core::db;
use crate::core::error::Error;
use crate::core::settings::colours::ColourSettings;

pub mod settings_keys {
    pub const COLOUR_PRIMARY: &str = "colour.primary";
    pub const COLOUR_SECONDARY: &str = "colour.secondary";

    pub const THEME: &str = "theme";
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub colours: ColourSettings,
    pub theme: theme::Theme,
}
impl Settings {
    pub fn init() -> Result<Settings, Error> {
        let stored_settings: Vec<db::schema::Settings> =
            db::select("SELECT key, value FROM settings", rusqlite::params![])?;

        let colours = ColourSettings::init(&stored_settings)?;
        let theme = theme::Theme::from_str(get_or_insert_setting(
            &stored_settings,
            settings_keys::THEME,
            theme::DEFAULT_THEME.as_str(),
        )?);

        Ok(Self { colours, theme })
    }
}

fn get_or_insert_setting<'a>(
    stored_settings: &'a [db::schema::Settings],
    key: &str,
    default_value: &'a str,
) -> Result<&'a str, Error> {
    match stored_settings.iter().find(|item| item.key == key) {
        Some(item) => Ok(item.value.as_str()),
        None => {
            db::execute(
                "INSERT INTO settings (key, value ) VALUES (?1, ?2)",
                rusqlite::params![key, default_value],
            )?;
            Ok(default_value)
        }
    }
}
