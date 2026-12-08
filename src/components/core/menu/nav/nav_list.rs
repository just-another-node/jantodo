use dioxus::prelude::*;

use crate::components::buttons::IconButton;
use crate::components::core::CssLinker;
use crate::components::media::icon::IconType;

#[derive(PartialEq, Clone, Props)]
pub struct NavListProps {
    pub title: String,
    pub children: Element,
    pub manage_on_click: Option<EventHandler<()>>,
}

#[component]
pub fn NavList(props: NavListProps) -> Element {
    rsx! (
        CssLinker { asset: asset!("./nav_list.css") }
        div { class: "nav-list-wrapper",
            div { class: "nav-list__title",
                "{props.title}"
                if let Some(on_click) = props.manage_on_click {
                    IconButton {
                        icon: IconType::Edit,
                        highlighted: true,
                        on_click: move || { on_click.call(()) },
                    }
                }
            }
            {props.children}
        }
    )
}
