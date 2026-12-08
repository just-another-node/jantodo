use crate::core::utils::platform::{self, Platform};

pub fn add_platform(class: &str) -> String {
    match platform::get() {
        Platform::Desktop => format!("{class} {class}--desktop"),
        Platform::Mobile => format!("{class} {class}--mobile"),
        Platform::Unknown => format!("{class} {class}--desktop"),
    }
}
