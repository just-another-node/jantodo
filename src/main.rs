use crate::core::settings::colours;
use crate::core::utils::{
    log::{self, LogType},
    platform, styles, view,
};
use crate::core::InitOk;
use dioxus::prelude::*;

use components::core::{menu::Menu, Content, CssLinker, Fonts, TitleBar};
use components::feedback::{toast_stack, ToastStack};
use components::modals::{AddTask, ManageProjects, ManageTags};

mod components;
mod core;

fn main() {
    let builder = LaunchBuilder::new();

    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    let builder = builder.with_cfg(desktop_config());

    builder.launch(AppOrError)
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn desktop_config() -> dioxus::desktop::Config {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

    let window = WindowBuilder::new()
        .with_inner_size(LogicalSize::new(1200, 800))
        .with_resizable(false)
        .with_transparent(true)
        .with_title("JanToDo");

    #[cfg(target_os = "macos")]
    let window = {
        use dioxus::desktop::tao::platform::macos::WindowBuilderExtMacOS;

        window
            .with_fullsize_content_view(true)
            .with_titlebar_transparent(true)
            .with_title_hidden(true)
    };

    Config::new().with_window(window)
}

#[component]
fn AppOrError() -> Element {
    let init_result = use_signal(|| {
        let result = core::init();

        if let Err(err) = &result {
            log::new("main.rs", err.to_string(), LogType::Error);
        }

        result
    });

    let result_guard = init_result.read();
    match &*result_guard {
        Ok(init_data) => rsx!(
            App { init_data: init_data.clone() }
        ),
        Err(_) => {
            rsx!(
                AppError {}
            )
        }
    }
}

#[component]
fn App(init_data: InitOk) -> Element {
    let projects = use_signal(|| init_data.projects);
    use_context_provider(|| projects);

    let tags = use_signal(|| init_data.tags);
    use_context_provider(|| tags);

    let tasks = use_signal(|| init_data.tasks);
    use_context_provider(|| tasks);

    let colour_profile = use_signal(|| init_data.settings.colours.profile());
    use_context_provider(|| colour_profile);
    let css_vars = use_memo(move || colours::build_css_vars(&colour_profile.read()));

    let theme = use_signal(|| init_data.settings.theme);
    use_context_provider(|| theme);

    let toasts_dispatch = toast_stack::use_toast_dispatch();
    use_context_provider(|| toasts_dispatch);

    let mut view_state = use_signal(|| view::ViewState::init());
    use_context_provider(|| view_state);

    let is_inert = use_memo(move || view_state.read().current_modal.is_some());

    let current_modal = match view_state.read().current_modal {
        Some(view::ModalType::ManageProjects) => {
            rsx!(
                ManageProjects {}
            )
        }
        Some(view::ModalType::ManageTags) => {
            rsx!(
                ManageTags {}
            )
        }
        Some(view::ModalType::AddTask) => {
            rsx!(
                AddTask {}
            )
        }
        None => {
            rsx!()
        }
    };

    use_future(move || async move {
        let mut eval = document::eval(
            r#"
                document.addEventListener("keydown", (event) => {
                    if (event.repeat || event.isComposing) {
                        return;
                    }

                    if (event.key === "Escape") {
                        dioxus.send("Escape");
                    }
                    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "n") {
                        event.preventDefault();
                        dioxus.send("NewTask");
                    }
                    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "p") {
                        event.preventDefault();
                        dioxus.send("ManageProjects");
                    }
                    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "t") {
                        event.preventDefault();
                        dioxus.send("ManageTags");
                    }
                }, { capture: true });
            "#,
        );

        while let Ok(key) = eval.recv::<String>().await {
            match key.as_str() {
                "Escape" => view_state.write().current_modal = None,
                "NewTask" => {
                    if view_state.read().current_modal.is_none() {
                        view_state.write().current_modal = Some(view::ModalType::AddTask)
                    }
                }
                "ManageProjects" => {
                    if view_state.read().current_modal.is_none() {
                        view_state.write().current_modal = Some(view::ModalType::ManageProjects)
                    }
                }
                "ManageTags" => {
                    if view_state.read().current_modal.is_none() {
                        view_state.write().current_modal = Some(view::ModalType::ManageTags)
                    }
                }
                _ => {}
            }
        }
    });

    rsx! {
        CssLinker { asset: asset!("./main.css") }
        Fonts {}
        div {
            class: format!("app app--{}", theme.read().as_str()),
            style: css_vars(),
            if platform::is_desktop() {
                TitleBar {}
            }
            div { class: styles::add_platform("app__content"),
                Menu { is_inert: is_inert() }
                Content { is_inert: is_inert() }
            }
            ToastStack {}
            {current_modal}
        }
    }
}

#[component]
fn AppError() -> Element {
    rsx!(
        CssLinker { asset: asset!("./main.css") }
        Fonts {}
        div { class: "app-error",
            h1 { "JanToDo" }
            span { "Something went wrong while loading the app." }
            if platform::is_desktop() {
                div { class: "app-error__buttons",
                    button {
                        onclick: move |_| {
                            let restart = std::env::current_exe()
                                .and_then(|exe| {
                                    std::process::Command::new(exe).args(std::env::args_os().skip(1)).spawn()
                                });
                            match restart {
                                Ok(_) => {
                                    dioxus_desktop::use_window().close();
                                }
                                Err(err) => {
                                    log::new(
                                        "main.rs",
                                        format!("Failed to restart app: {err}"),
                                        LogType::Error,
                                    );
                                }
                            }
                        },
                        "Try Again"
                    }
                    button {
                        onclick: move |_| {
                            dioxus_desktop::use_window().close();
                        },
                        "Close App"
                    }
                }
            }
            if platform::is_mobile() {
                p { "Please quit the app and try open it again." }
            }
        }
    )
}
