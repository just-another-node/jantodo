use dioxus::prelude::*;

use crate::components::core::CssLinker;
use crate::components::media::icon::{Icon, IconFill, IconType};

#[derive(PartialEq, Clone, Props)]
pub struct NavItemProps {
    pub title: String,
    pub icon: IconType,
    pub on_click: EventHandler<()>,
    #[props(default = false)]
    pub active: bool,
}

#[component]
pub fn NavItem(props: NavItemProps) -> Element {
    let mut class: String = "nav-item".into();
    if props.active {
        class.push_str(" nav-item--active");
    }
    rsx!(
        CssLinker { asset: asset!("./nav_item.css") }
        button { class, onclick: move |_| { props.on_click.call(()) },
            Icon { fill: IconFill::White, icon: props.icon }
            span { "{props.title}" }
        }
    )
}
