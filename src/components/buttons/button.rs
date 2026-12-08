use crate::core::utils::props::ColourProp;
use dioxus::prelude::*;

use crate::components::core::CssLinker;

#[derive(Props, Clone, PartialEq)]
pub struct ButtonProps {
    #[props(default = ColourProp::Dark)]
    background: ColourProp,
    #[props(default = None)]
    on_click: Option<EventHandler<()>>,
    title: String,
    #[props(default = false)]
    submit: bool,
}

#[component]
pub fn Button(props: ButtonProps) -> Element {
    rsx!(
        CssLinker { asset: asset!("./button.css") }
        button {
            class: format!("button button--{}", props.background.as_str()),
            r#type: if props.submit { "submit" } else { "button" },
            onclick: move |_| {
                if let Some(callback) = props.on_click {
                    callback.call(())
                }
            },
            "{props.title}"
        }
    )
}
