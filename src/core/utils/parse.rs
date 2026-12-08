use crate::core::error::{Error, ParseError};
use chrono::prelude::*;
use uuid::Uuid;

pub fn str_to_u8(value: &str) -> Result<u8, Error> {
    let int: u8 = value
        .parse()
        .map_err(|err| ParseError::ParseIntFailed { source: err })?;
    Ok(int)
}

pub fn limit_string(value: &str, length: usize) -> String {
    if value.chars().take(length.saturating_add(1)).count() <= length {
        return value.to_owned();
    }

    const SUFFIX: &str = "...";

    if length <= SUFFIX.len() {
        return SUFFIX[..length].to_owned();
    }

    let prefix_length = length - SUFFIX.len();
    let end = value
        .char_indices()
        .nth(prefix_length)
        .map_or(value.len(), |(index, _)| index);

    format!("{}{}", value[..end].trim_end(), SUFFIX)
}

pub fn string_to_uuid(value: &str) -> Result<Uuid, Error> {
    let uuid = Uuid::parse_str(value).map_err(|err| ParseError::ParseUuidFailed { source: err })?;
    Ok(uuid)
}

pub fn optional_string_to_uuid(value: Option<String>) -> Result<Option<Uuid>, Error> {
    value.as_deref().map(string_to_uuid).transpose()
}

pub fn string_to_utc(value: &str) -> Result<DateTime<Utc>, Error> {
    let date = value
        .parse::<DateTime<Utc>>()
        .map_err(|err| ParseError::ParseDateFailed { source: err })?;
    Ok(date)
}

pub fn optional_string_to_utc(value: Option<String>) -> Result<Option<DateTime<Utc>>, Error> {
    value.as_deref().map(string_to_utc).transpose()
}
