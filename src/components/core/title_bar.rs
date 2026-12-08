use dioxus::prelude::*;
use dioxus_desktop::use_window;

use crate::components::core::CssLinker;

#[component]
pub fn TitleBar() -> Element {
    let window = use_window();
    rsx! (
        CssLinker { asset: asset!("./title_bar.css") }
        div { class: "title-bar",
            div {
                class: "title-bar__drag",
                onmousedown: move |_| {
                    let _ = window.drag_window();
                },
            }
        }
    )
}
