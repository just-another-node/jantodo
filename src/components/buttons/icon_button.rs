use dioxus::prelude::*;

use crate::components::core::CssLinker;
use crate::components::media::icon::{Icon, IconFill, IconType};
use crate::core::settings::colours::RGB;
use crate::core::utils::props;

#[derive(Clone, Props, PartialEq)]
pub struct IconButtonProps {
    icon: IconType,
    #[props(default = None)]
    icon_custom_fill: Option<RGB>,
    on_click: EventHandler<()>,
    #[props(default = props::SizeProp::Medium)]
    size: props::SizeProp,
    #[props(default = false)]
    highlighted: bool,
    #[props(default = props::ColourProp::Light)]
    background: props::ColourProp,
    #[props(default = props::SizeProp::Medium)]
    icon_size: props::SizeProp,
}

#[component]
pub fn IconButton(props: IconButtonProps) -> Element {
    let mut class = format!(
        "icon-button icon-button--{} icon-button--{} icon-button--icon-{}",
        props.size.as_str(),
        props.background.as_str(),
        props.icon_size.as_str(),
    );
    if props.highlighted {
        class.push_str(" icon-button--highlighted");
    }

    rsx! (
        CssLinker { asset: asset!("./icon_button.css") }
        button {
            class,
            r#type: "button",
            onclick: move |_| { props.on_click.call(()) },
            Icon {
                icon: props.icon,
                fill: IconFill::White,
                custom_fill: props.icon_custom_fill,
            }
        }
    )
}
