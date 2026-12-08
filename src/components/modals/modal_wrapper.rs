use crate::core::utils::props::{PositionProp, SizeProp};
use crate::core::utils::view::ViewState;
use dioxus::prelude::*;

use crate::components::buttons::CloseButton;
use crate::components::core::CssLinker;

#[component]
pub fn ModalWrapper(children: Element) -> Element {
    let mut view_state = use_context::<Signal<ViewState>>();
    rsx! (
        CssLinker { asset: asset!("./modal_wrapper.css") }
        div {
            class: "modal-wrapper",
            onclick: move |_| {
                view_state.write().current_modal = None;
            },
            div {
                onclick: move |event| {
                    event.stop_propagation();
                },
                {children}
            }
            CloseButton {
                on_close: move || { view_state.write().current_modal = None },
                position: Some(PositionProp::TopRight),
                size: SizeProp::Medium,
            }
        }

    )
}
