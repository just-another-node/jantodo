use crate::core::projects;
use crate::core::tags;
use crate::core::tasks;
use crate::core::utils::{log, styles, view};
use dioxus::prelude::*;

use crate::components::buttons::AddButton;
use crate::components::core::CssLinker;
use crate::components::feedback::toast::ToastType;
use crate::components::feedback::toast_stack::{ToastDispatch, ToastItem};
use crate::components::inputs::{SelectInput, TextInput};
use crate::components::media::icon::{Icon, IconFill};
use crate::components::modals::ModalWrapper;

#[component]
pub fn AddTask() -> Element {
    let task_content: Signal<String> = use_signal(|| String::new());
    let mut task_project: Signal<Option<projects::Project>> = use_signal(|| None);
    let mut task_tags: Signal<Vec<tags::Tag>> = use_signal(|| vec![]);
    let mut tasks_state = use_context::<Signal<Vec<tasks::Task>>>();
    let tag_state = use_context::<Signal<Vec<tags::Tag>>>();
    let project_state = use_context::<Signal<Vec<projects::Project>>>();
    let mut toast_dispatch = use_context::<ToastDispatch>();
    let mut view_state = use_context::<Signal<view::ViewState>>();
    let mut selected_project = use_signal(|| String::new());
    let mut selected_tag = use_signal(|| String::new());
    let tags_iter = task_tags.read().clone();
    rsx!(
        CssLinker { asset: asset!("./add_task.css") }
        ModalWrapper {
            div { class: styles::add_platform("add-task".into()),
                form {
                    onsubmit: move |event| {
                        event.prevent_default();

                        save_task(
                            task_content(),
                            &task_tags,
                            &task_project,
                            &mut tasks_state,
                            &mut toast_dispatch,
                            &mut view_state,
                        );
                    },
                    div { class: "add-task__wrapper",
                        div { class: "add-task__input",
                            TextInput {
                                placeholder: "My task...",
                                value_store: task_content,
                            }
                        }
                        div { class: "add-task__button",
                            AddButton { submit: true }
                        }
                    }
                    div { class: "add-task__meta",
                        if let Some(project) = task_project() {
                            div {
                                class: "add-task__project",
                                key: "{project.id}",
                                div {
                                    Icon {
                                        icon: project.icon,
                                        fill: IconFill::White,
                                    }
                                }
                                "{project.name}"
                                button {
                                    class: "add-task__meta__button",
                                    r#type: "button",
                                    onclick: move |_| {
                                        task_project.set(None);
                                        selected_project.set("".into());
                                    },
                                    "x"
                                }
                            }
                        }
                        for tag in tags_iter {
                            div {
                                class: "add-task__tag",
                                key: "{tag.id}",
                                style: "background-color: {tag.colour.as_css_string()}; color: contrast-color({tag.colour.as_css_string()});",
                                "{tag.name}"
                                button {
                                    class: "add-task__meta__button",
                                    r#type: "button",
                                    onclick: {
                                        let mut tags = task_tags.clone();
                                        move |_| {
                                            tags.write().retain(|t| t.id != tag.id);
                                        }
                                    },
                                    "x"
                                }
                            }
                        }
                    }
                    div { class: "add-task__selects",
                        div { class: "add-task__selects__input",
                            SelectInput {
                                select_text: "Select Project...",
                                selected_option: selected_project.clone(),
                                on_change: move |value| {
                                    if let Some(project) = project_state.iter().find(|p| p.id.to_string() == value) {
                                        task_project.set(Some(project.clone()));
                                    } else {
                                        task_project.set(None);
                                    }
                                    selected_project.set(value);
                                },
                                options: project_state
                                    .read()
                                    .iter()
                                    .map(|p| (p.id.to_string(), p.name.clone()))
                                    .collect::<Vec<(String, String)>>(),
                            }
                        }
                        div { class: "add-task__selects__input",
                            SelectInput {
                                select_text: "Add Tag...",
                                selected_option: selected_tag.clone(),
                                on_change: move |value| {
                                    if let Some(tag) = tag_state.read().iter().find(|t| t.id.to_string() == value) {
                                        if !task_tags.read().contains(tag) {
                                            task_tags
                                            .write()
                                            .push(tag.clone());
                                        }
                                    }
                                    selected_tag.set("".into());
                                },
                                options: tag_state
                                    .read()
                                    .iter()
                                    .map(|t| (t.id.to_string(), t.name.clone()))
                                    .collect::<Vec<(String, String)>>(),
                            }
                        }
                    }
                }
            }
        }
    )
}

fn save_task(
    content: String,
    task_tags: &Signal<Vec<tags::Tag>>,
    task_project: &Signal<Option<projects::Project>>,
    task_state: &mut Signal<Vec<tasks::Task>>,
    toast_dispatch: &mut ToastDispatch,
    view_state: &mut Signal<view::ViewState>,
) {
    if !content.trim().is_empty() {
        let project_id = task_project.read().as_ref().map(|project| project.id);
        match tasks::add(content, project_id, task_tags.cloned()) {
            Ok(task) => {
                task_state.write().push(task);
                view_state.write().current_modal = None;
            }
            Err(err) => {
                let _ = log::new(
                    "add_task.rs",
                    format!("Failed to save task: {err}"),
                    log::LogType::Error,
                );
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    "Something went wrong while saving the task.".into(),
                    ToastType::Danger,
                ));
            }
        }
    }
}
