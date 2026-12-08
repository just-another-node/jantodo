use crate::core::settings::theme::{self, Theme};
use crate::core::utils::log::{self, LogType};
use dioxus::prelude::*;

use crate::components::core::CssLinker;
use crate::components::feedback::toast::ToastType;
use crate::components::feedback::toast_stack::{ToastDispatch, ToastItem};
use crate::components::media::icon::{Icon, IconFill, IconType};

#[component]
pub fn ThemeInput() -> Element {
    let mut toasts_dispatch = use_context::<ToastDispatch>();
    let mut theme_value = use_context::<Signal<Theme>>();

    rsx!(
        CssLinker { asset: asset!("./theme_input.css") }
        div {
            class: format!("theme-input theme-input--{}", theme_value.read().as_str()),
            onclick: move |_| {
                let next_theme = match *theme_value.read() {
                    Theme::Light => Theme::Dark,
                    Theme::Dark => Theme::Light,
                };
                match theme::save_theme(next_theme) {
                    Ok(()) => *theme_value.write() = next_theme,
                    Err(err) => {
                        let _ = log::new("theme_input.rs", err.to_string(), LogType::Error);
                        let _ = toasts_dispatch
                            .add(
                                ToastItem::init(
                                    "Error".into(),
                                    "Failed to save theme to settings.".into(),
                                    ToastType::Danger,
                                ),
                            );
                    }
                }
            },
            div { class: "theme-input__light",
                Icon { icon: IconType::Light, fill: IconFill::White }
            }
            div { class: "theme-input__dark",
                Icon { icon: IconType::Dark, fill: IconFill::White }
            }
        }
    )
}
