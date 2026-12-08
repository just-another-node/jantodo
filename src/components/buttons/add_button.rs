use crate::core::utils::props::SizeProp;
use dioxus::prelude::*;

use crate::components::core::CssLinker;
use crate::components::media::icon::{Icon, IconFill, IconType};

#[derive(Clone, Props, PartialEq)]
pub struct AddButtonProps {
    #[props(default = "")]
    title: &'static str,
    #[props(default = SizeProp::Medium)]
    size: SizeProp,
    #[props(default = None)]
    on_click: Option<EventHandler<()>>,
    #[props(default = false)]
    submit: bool,
}

#[component]
pub fn AddButton(props: AddButtonProps) -> Element {
    rsx! (
        CssLinker { asset: asset!("./add_button.css") }
        button {
            class: format!("add-button add-button--{}", props.size.as_str()),
            r#type: if props.submit { "submit" } else { "button" },
            onclick: move |_| {
                if let Some(callback) = props.on_click {
                    callback.call(());
                }
            },
            Icon { icon: IconType::Add, fill: IconFill::White }
            "{props.title}"
        }
    )
}
