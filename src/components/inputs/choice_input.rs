use dioxus::prelude::*;

use crate::components::buttons::Button;
use crate::components::core::CssLinker;
use crate::core::utils::props::ColourProp;

#[derive(Props, Clone, PartialEq)]
pub struct ChoiceInputProps {
    question: &'static str,
    option_1: &'static str,
    option_2: &'static str,
    on_option_1: EventHandler<()>,
    on_option_2: EventHandler<()>,
    on_close: EventHandler<()>,
}

#[component]
pub fn ChoiceInput(props: ChoiceInputProps) -> Element {
    rsx!(
        CssLinker { asset: asset!("./choice_input.css") }
        div { class: "choice-input",
            span { "{props.question}" }
            div { class: "choice-input__buttons",
                Button {
                    title: "{props.option_1}",
                    on_click: props.on_option_1,
                    background: ColourProp::Primary,
                }
                Button {
                    title: "{props.option_2}",
                    on_click: props.on_option_2,
                    background: ColourProp::Secondary,
                }
                Button { title: "Cancel", on_click: props.on_close }
            }
        }
    )
}
