use dioxus::prelude::*;

use crate::components::core::CssLinker;

#[derive(Props, Clone, PartialEq)]
pub struct SelectInputProps {
    on_change: EventHandler<String>,
    options: Vec<(String, String)>,
    select_text: &'static str,
    selected_option: Signal<String>,
}

#[component]
pub fn SelectInput(props: SelectInputProps) -> Element {
    let selected = props.selected_option.read();
    let selected = selected.as_str();

    rsx!(
        CssLinker { asset: asset!("./select_input.css") }
        div { class: "select-input",
            select {
                onchange: move |event| {
                    props.on_change.call(event.value());
                },
                option { value: "", selected: if selected.is_empty() { true }, "{props.select_text}" }
                for (value , label) in props.options {
                    option {
                        key: "{value}",
                        value: "{value}",
                        selected: if selected == value { true },
                        "{label}"
                    }
                }
            }
        }
    )
}
