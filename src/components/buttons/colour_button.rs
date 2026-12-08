use dioxus::prelude::*;

use crate::components::core::CssLinker;
use crate::core::settings::colours::RGB;
use crate::core::utils::props;

#[derive(Clone, Props, PartialEq)]
pub struct ColourButtonProps {
    colour: RGB,
    on_click: EventHandler<()>,
    #[props(default = props::SizeProp::Medium)]
    size: props::SizeProp,
}

#[component]
pub fn ColourButton(props: ColourButtonProps) -> Element {
    rsx! (
        CssLinker { asset: asset!("./colour_button.css") }
        button {
            class: format!("colour-button colour-button--{}", props.size.as_str()),
            r#type: "button",
            onclick: move |_| { props.on_click.call(()) },
            style: format!("background-color: {}", props.colour.as_css_string()),
        }
    )
}
