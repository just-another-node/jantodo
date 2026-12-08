use dioxus::prelude::*;

use crate::components::core::CssLinker;

#[derive(Props, Clone, PartialEq)]
pub struct TextInputProps {
    placeholder: &'static str,
    value_store: Signal<String>,
    on_key_down: Option<EventHandler<Event<KeyboardData>>>,
}

#[component]
pub fn TextInput(mut props: TextInputProps) -> Element {
    rsx!(
        CssLinker { asset: asset!("./text_input.css") }
        input {
            class: "text-input",
            placeholder: props.placeholder,
            value: "{props.value_store.read()}",
            oninput: move |event| props.value_store.set(event.value()),
            onkeydown: move |event| {
                if let Some(handler) = props.on_key_down {
                    handler.call(event);
                }
            },
        }
    )
}
