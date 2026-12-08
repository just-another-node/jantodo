use dioxus::prelude::*;

use crate::components::buttons::Button;
use crate::components::core::CssLinker;
use crate::components::inputs::colour_picker::ColourPicker;
use crate::core::settings::colours::RGB;
use crate::core::tags::Tag;
use crate::core::utils::props::ColourProp;

#[derive(Props, Clone, PartialEq)]
pub struct ColourInputProps {
    initial_colour: Tag,
    presets: Vec<RGB>,
    on_close: EventHandler<()>,
    on_select: EventHandler<RGB>,
}

#[component]
pub fn ColourInput(props: ColourInputProps) -> Element {
    let initial_colour = props.initial_colour.colour;
    let mut chosen_colour = use_signal(|| initial_colour);

    rsx!(
        CssLinker { asset: asset!("./colour_input.css") }
        div { class: "colour-input",
            div { class: "colour-input__presets",
                for preset in props.presets {
                    button {
                        class: "colour-input__presets__button",
                        r#type: "button",
                        style: format!("background-color: {}", preset.as_css_string()),
                        onclick: move |_| chosen_colour.set(preset),
                    }
                }
            }
            ColourPicker {
                colour: chosen_colour,
                on_change: move |new_colour: RGB| chosen_colour.set(new_colour),
            }
            div { class: "colour-input__buttons",
                Button { title: "Cancel", on_click: props.on_close }
                Button {
                    title: "Save",
                    background: ColourProp::Primary,
                    on_click: move |_| props.on_select.call(chosen_colour()),
                }
            }
        }
    )
}
