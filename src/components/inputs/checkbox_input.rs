use dioxus::prelude::*;

use crate::components::core::CssLinker;

#[derive(Props, Clone, PartialEq)]
pub struct CheckboxInputProps {
    on_change: EventHandler<bool>,
    #[props(default = false)]
    is_checked: bool,
}

#[component]
pub fn CheckboxInput(props: CheckboxInputProps) -> Element {
    rsx!(
        CssLinker { asset: asset!("./checkbox_input.css") }
        input {
            r#type: "checkbox",
            class: "checkbox-input",
            checked: props.is_checked,
            onchange: move |event| { props.on_change.call(event.checked()) },
        }
    )
}
