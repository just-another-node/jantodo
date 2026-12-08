use dioxus::prelude::*;

use crate::components::buttons::CloseButton;
use crate::components::core::CssLinker;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastType {
    Success,
    Danger,
}
impl ToastType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ToastType::Success => "success",
            ToastType::Danger => "danger",
        }
    }
}

#[derive(Clone, Props, PartialEq)]
pub struct ToastProps {
    variant: ToastType,
    title: String,
    message: String,
    on_close: EventHandler<()>,
}

#[component]
pub fn Toast(props: ToastProps) -> Element {
    rsx!(
        CssLinker { asset: asset!("./toast.css") }
        div { class: "toast",
            div { class: "toast__header",
                span { "{props.title}" }
                CloseButton { on_close: props.on_close }
            }
            div { class: "toast__content", "{props.message}" }
            div { class: format!("toast__footer toast__footer--{}", props.variant.as_str()) }
        }
    )
}
