use crate::core::utils::platform;
use crate::core::utils::props;
use crate::core::utils::styles;
use dioxus::prelude::*;

use crate::components::buttons::IconButton;
use crate::components::core::CssLinker;
use crate::components::media::icon::{Icon, IconFill, IconType};

#[derive(Clone, PartialEq)]
pub struct ListNavItem {
    pub id: String,
    pub title: String,
    pub icon: IconType,
    pub on_click: EventHandler<()>,
}

#[derive(Props, Clone, PartialEq)]
pub struct ListNavProps {
    title: &'static str,
    items: Vec<ListNavItem>,
    on_close: EventHandler<()>,
}

#[component]
pub fn ListNav(props: ListNavProps) -> Element {
    rsx!(
        CssLinker { asset: asset!("./list_nav.css") }
        div { class: styles::add_platform("list-nav".into()),
            div { class: "list-nav__header",
                if platform::is_mobile() {
                    IconButton {
                        icon: IconType::Back,
                        on_click: props.on_close,
                        background: props::ColourProp::Primary,
                    }
                }
                h1 { "{props.title}" }
            }
            for item in props.items.iter() {
                {
                    let on_click = item.on_click.clone();
                    rsx! {
                        button {
                            key: "{item.id}",
                            class: "list-nav__row",
                            r#type: "button",
                            onclick: {
                                move |_| {
                                    on_click.call(());
                                }
                            },
                            Icon { icon: item.icon, fill: IconFill::White }
                            span { "{item.title}" }
                        }
                    }
                }
            }
        }
    )
}
