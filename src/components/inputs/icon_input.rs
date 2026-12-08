use dioxus::prelude::*;

use crate::components::buttons::Button;
use crate::components::core::CssLinker;
use crate::components::media::icon;

#[derive(Props, Clone, PartialEq)]
pub struct IconInputProps {
    on_close: EventHandler<()>,
    on_select: EventHandler<icon::IconType>,
}

#[component]
pub fn IconInput(props: IconInputProps) -> Element {
    let icons = icon::IconType::init_vec();
    rsx!(
        CssLinker { asset: asset!("./icon_input.css") }
        div { class: "icon-input",
            div { class: "icon-input__icons",
                for option in icons {
                    button {
                        key: "{option.as_str()}",
                        class: "icon-input__icons__button",
                        r#type: "button",
                        onclick: move |_| { props.on_select.call(option) },
                        icon::Icon { icon: option }
                    }
                }
            }
            Button { title: "Cancel", on_click: props.on_close }
        }
    )
}
