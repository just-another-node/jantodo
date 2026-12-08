use dioxus::prelude::*;

#[component]
pub fn CssLinker(asset: Asset) -> Element {
    rsx!(document::Link {
        rel: "stylesheet",
        href: asset
    })
}
