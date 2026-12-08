use dioxus::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::components::core::CssLinker;
use crate::components::feedback::toast::{Toast, ToastType};

const DEFAULT_DURATION: Duration = Duration::from_secs(3);
static NEXT_TOAST_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, PartialEq)]
pub struct ToastItem {
    id: u64,
    title: String,
    message: String,
    variant: ToastType,
    auto_close_after: Option<Duration>,
}
impl ToastItem {
    pub fn init(title: String, message: String, variant: ToastType) -> Self {
        Self {
            id: NEXT_TOAST_ID.fetch_add(1, Ordering::Relaxed),
            title,
            message,
            variant,
            auto_close_after: Some(DEFAULT_DURATION),
        }
    }
}

#[derive(Clone, Copy)]
pub struct ToastDispatch {
    toasts: Signal<Vec<ToastItem>>,
}
impl ToastDispatch {
    pub fn add(&mut self, toast: ToastItem) -> u64 {
        let id = toast.id;
        self.toasts.write().push(toast);
        id
    }

    pub fn remove(&mut self, id: u64) {
        self.toasts.write().retain(|toast| toast.id != id);
    }
}

pub fn use_toast_dispatch() -> ToastDispatch {
    ToastDispatch {
        toasts: use_signal(|| vec![]),
    }
}

#[component]
pub fn ToastStack() -> Element {
    let dispatch = use_context::<ToastDispatch>();
    let items = dispatch.toasts.read().clone();

    rsx! {
        CssLinker { asset: asset!("./toast_stack.css") }
        div { class: "toast-stack",
            for item in items {
                ToastRow { key: "{item.id}", item }
            }
        }
    }
}

#[component]
fn ToastRow(item: ToastItem) -> Element {
    let mut dispatch = use_context::<ToastDispatch>();
    let id = item.id;
    let auto_close_after = item.auto_close_after;

    use_future(move || async move {
        if let Some(duration) = auto_close_after {
            tokio::time::sleep(duration).await;
            dispatch.remove(id);
        }
    });

    rsx!(
        Toast {
            title: item.title,
            message: item.message,
            variant: item.variant,
            on_close: move |_| dispatch.remove(id),
        }
    )
}
