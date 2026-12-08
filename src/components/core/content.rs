use crate::core::utils::{styles, view};

use dioxus::prelude::*;

use crate::components::core::CssLinker;
use crate::components::views::{Settings, Tasks};

#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    is_inert: bool,
}

#[component]
pub fn Content(props: ContentProps) -> Element {
    let view_state = use_context::<Signal<view::ViewState>>();

    rsx!(
        CssLinker { asset: asset!("./content.css") }
        div {
            class: styles::add_platform("content".into()),
            inert: if props.is_inert { true },
            match view_state.read().current_view.as_ref() {
                Some(view::ViewType::Settings) => rsx! {
                    Settings {}
                },
                Some(view::ViewType::Tasks) => rsx! {
                    Tasks {}
                },
                None => rsx! {},
            }
        }
    )
}
