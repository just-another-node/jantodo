use crate::components::core::CssLinker;
use crate::core::utils::props;
use dioxus::prelude::*;

#[derive(Clone, Props, PartialEq)]
pub struct CloseButtonProps {
    position: Option<props::PositionProp>,
    #[props(default = props::SizeProp::Small)]
    size: props::SizeProp,
    on_close: EventHandler<()>,
}

#[component]
pub fn CloseButton(props: CloseButtonProps) -> Element {
    let mut class = format!("close-button close-button--{}", props.size.as_str());
    if let Some(position) = props.position {
        class.push_str(" close-button--");
        class.push_str(position.as_str());
    }

    rsx! (
        CssLinker { asset: asset!("./close_button.css") }
        button {
            class,
            r#type: "button",
            onclick: move |_| props.on_close.call(()),
            span { "x" }
        }
    )
}
