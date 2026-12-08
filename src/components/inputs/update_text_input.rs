use crate::core::projects;
use crate::core::tags;
use dioxus::prelude::*;

use crate::components::buttons::Button;
use crate::components::core::CssLinker;
use crate::components::feedback::toast::ToastType;
use crate::components::feedback::toast_stack::{ToastDispatch, ToastItem};
use crate::components::inputs::TextInput;
use crate::core::utils::props::ColourProp;

#[derive(Clone, Copy, PartialEq)]
pub enum UpdateTextInputValidator {
    Project,
    Tag,
}
impl UpdateTextInputValidator {
    fn validate(self, name: &str, names: &[String]) -> Result<(), String> {
        match self {
            Self::Project => projects::validate(name, names),
            Self::Tag => tags::validate(name, names),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct UpdateTextInputProps {
    current_name: String,
    current_names: Vec<String>,
    current_key: &'static str,
    on_close: EventHandler<()>,
    on_update: EventHandler<String>,
    validator: UpdateTextInputValidator,
    placeholder: &'static str,
}

#[component]
pub fn UpdateTextInput(props: UpdateTextInputProps) -> Element {
    let name_state: Signal<String> = use_signal(|| String::new());
    let mut toast_dispatch = use_context::<ToastDispatch>();
    rsx!(
        CssLinker { asset: asset!("./update_text_input.css") }
        div { class: "update-text-input",
            span { "Current {props.current_key}: {props.current_name}" }
            TextInput { placeholder: props.placeholder, value_store: name_state }
            div { class: "update-text-input__buttons",
                Button {
                    title: "Update",
                    on_click: move |_| {
                        let name = name_state();
                        match props.validator.validate(&name, &props.current_names) {
                            Ok(()) => props.on_update.call(name),
                            Err(err) => {
                                toast_dispatch
                                    .add(ToastItem::init("Error".into(), err, ToastType::Danger));
                            }
                        }
                    },
                    background: ColourProp::Primary,
                }
                Button { title: "Cancel", on_click: props.on_close }
            }
        }
    )
}
