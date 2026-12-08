use dioxus::prelude::*;

use crate::components::core::CssLinker;

#[component]
pub fn Settings() -> Element {
    rsx!(
        CssLinker { asset: asset!("./settings.css") }
        div { class: "settings", "Settings" }
    )
}
