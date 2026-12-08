use crate::core::utils::{props, styles};
use dioxus::prelude::*;

use crate::components::core::CssLinker;

#[derive(Clone, Props, PartialEq)]
pub struct SeparatorProps {
    align: props::AlignProp,
    colour: props::ColourProp,
}

#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx!(
        CssLinker { asset: asset!("./separator.css") }
        div { class: format!("separator separator--{}", props.align.as_str()),
            div {
                class: format!(
                    "{} separator__inner--{}",
                    styles::add_platform("separator__inner".into()),
                    props.colour.as_str(),
                ),
            }
        }
    )
}
