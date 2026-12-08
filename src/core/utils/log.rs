use crate::core::files;
use chrono::Utc;
use std::io::Write as _;

pub enum LogType {
    Error,
}

impl LogType {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogType::Error => "ERROR",
        }
    }
}

pub fn new(file: &str, content: String, log_type: LogType) {
    let entry = format!(
        "{}: [{}] {} - {}",
        Utc::now(),
        log_type.as_str(),
        file,
        content
    );

    let result =
        files::get_data_path().and_then(|root| files::append(&root.join("app.log"), &entry, true));

    if let Err(err) = result {
        let _ = writeln!(std::io::stderr().lock(), "{entry}\nLog write failed: {err}");
    }
}
