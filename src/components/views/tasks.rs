use crate::core::projects::Project;
use crate::core::tags::Tag;
use crate::core::tasks;
use crate::core::utils::log::{self, LogType};
use crate::core::utils::{platform, props::SizeProp, styles, view};
use dioxus::prelude::*;

use crate::components::buttons::{AddButton, IconButton};
use crate::components::core::CssLinker;
use crate::components::feedback::toast::ToastType;
use crate::components::feedback::toast_stack::{ToastDispatch, ToastItem};
use crate::components::inputs::CheckboxInput;
use crate::components::media::icon::IconType;

#[component]
pub fn Tasks() -> Element {
    let mut toast_dispatch = use_context::<ToastDispatch>();
    let mut view_state = use_context::<Signal<view::ViewState>>();
    let tags = use_context::<Signal<Vec<Tag>>>();
    let projects = use_context::<Signal<Vec<Project>>>();
    let mut tasks_state = use_context::<Signal<Vec<tasks::Task>>>();

    let (task_type, project_id, tag_id) = {
        let state = view_state.read();
        let params = &state.current_params;
        (params.task_type.clone(), params.project, params.tag)
    };
    let task_list = tasks_state.read();
    let (open, completed): (Vec<_>, Vec<_>) = task_list
        .iter()
        .filter(|task| match task_type.as_ref() {
            Some(view::TaskType::All) => true,
            Some(view::TaskType::Inbox) => task.project_id.is_none(),
            Some(view::TaskType::Project) => {
                project_id.is_some_and(|id| task.project_id == Some(id))
            }
            Some(view::TaskType::Tag) => tag_id.is_some_and(|id| task.tag_ids.contains(&id)),
            None => false,
        })
        .partition(|task| task.completed_at.is_none());

    let heading = match task_type.as_ref() {
        Some(view::TaskType::All) => "All Tasks".into(),
        Some(view::TaskType::Inbox) => "Inbox".into(),
        Some(view::TaskType::Project) => projects
            .read()
            .iter()
            .find(|project| Some(project.id) == project_id)
            .map(|project| project.name.clone())
            .unwrap_or_else(|| "Project Unavailable".into()),
        Some(view::TaskType::Tag) => tags
            .read()
            .iter()
            .find(|tag| Some(tag.id) == tag_id)
            .map(|tag| tag.name.clone())
            .unwrap_or_else(|| "Tag Unavailable".into()),
        None => "Tasks".into(),
    };

    rsx!(
        CssLinker { asset: asset!("./tasks.css") }
        div { class: styles::add_platform("tasks"),
            div { class: "tasks__header",
                div { class: "tasks__header__left",
                    if platform::is_mobile() {
                        IconButton {
                            icon: IconType::Menu,
                            on_click: move |_| {
                                view_state.write().mobile_menu_is_open = true;
                            },
                        }
                    }
                    h1 { "{heading}" }
                }
                AddButton {
                    title: "New Task",
                    size: SizeProp::Small,
                    on_click: Some(
                        Callback::new(move |_| {
                            view_state.write().current_modal = Some(view::ModalType::AddTask);
                        }),
                    ),
                }
            }
            div { class: "task-wrapper",
                for task in open {
                    div { class: "task", key: "{task.id}",
                        div { class: "task__content",
                            CheckboxInput {
                                is_checked: task.completed_at.is_some(),
                                on_change: {
                                    let mut task = task.clone();
                                    move |is_checked| {
                                        update_completed_at(
                                            &mut task,
                                            is_checked,
                                            &mut toast_dispatch,
                                            &mut tasks_state,
                                        );
                                    }
                                },
                            }
                            "{task.content}"
                        }
                        if !task.tag_ids.is_empty() {
                            div { class: "task__tags",
                                for tag_id in task.tag_ids.iter() {
                                    if let Some(tag) = tags.read().iter().find(|t| &t.id == tag_id) {
                                        div {
                                            class: "task__tag",
                                            style: "background-color: {tag.colour.as_css_string()}; color: contrast-color({tag.colour.as_css_string()});",
                                            "{tag.name}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "completed-wrapper",
                    for task in completed {
                        div { class: "task", key: "{task.id}",
                            div { class: "task__content",
                                CheckboxInput {
                                    is_checked: task.completed_at.is_some(),
                                    on_change: {
                                        let mut task = task.clone();
                                        move |is_checked| {
                                            update_completed_at(
                                                &mut task,
                                                is_checked,
                                                &mut toast_dispatch,
                                                &mut tasks_state,
                                            );
                                        }
                                    },
                                }
                                "{task.content}"
                            }
                            if !task.tag_ids.is_empty() {
                                div { class: "task__tags",
                                    for tag_id in task.tag_ids.iter() {
                                        if let Some(tag) = tags.read().iter().find(|t| &t.id == tag_id) {
                                            div {
                                                class: "task__tag",
                                                style: "background-color: {tag.colour.as_css_string()}; color: contrast-color({tag.colour.as_css_string()});",
                                                "{tag.name}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    )
}

fn update_completed_at(
    task: &mut tasks::Task,
    is_checked: bool,
    toast_dispatch: &mut ToastDispatch,
    tasks_state: &mut Signal<Vec<tasks::Task>>,
) {
    match tasks::update_completed(task, is_checked) {
        Ok(()) => {
            if let Some(stored_task) = tasks_state
                .write()
                .iter_mut()
                .find(|stored_task| stored_task.id == task.id)
            {
                stored_task.completed_at = task.completed_at
            }
        }
        Err(err) => {
            let _ = log::new(
                "tasks.rs",
                format!("Failed to update completed at status of task with error: {err}",).into(),
                LogType::Error,
            );
            toast_dispatch.add(ToastItem::init(
                "Error".into(),
                "Something went wrong while setting this task as completed.".into(),
                ToastType::Danger,
            ));
        }
    }
}
