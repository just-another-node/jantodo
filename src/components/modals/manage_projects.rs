use crate::components::feedback::toast::ToastType;
use crate::core::projects::{self, Project};
use crate::core::tasks;
use crate::core::utils::log::{self, LogType};
use crate::core::utils::{parse, styles, view};
use dioxus::prelude::*;

use crate::components::buttons::{AddButton, IconButton};
use crate::components::core::CssLinker;
use crate::components::feedback::toast_stack::{ToastDispatch, ToastItem};
use crate::components::inputs::update_text_input::{UpdateTextInput, UpdateTextInputValidator};
use crate::components::inputs::{ChoiceInput, IconInput, TextInput};
use crate::components::media::icon::IconType;
use crate::components::modals::ModalWrapper;

#[component]
pub fn ManageProjects() -> Element {
    let new_project_name: Signal<String> = use_signal(|| String::new());
    let mut toast_dispatch = use_context::<ToastDispatch>();
    let mut projects_state = use_context::<Signal<Vec<projects::Project>>>();
    let mut view_state = use_context::<Signal<view::ViewState>>();
    let mut tasks_state = use_context::<Signal<Vec<tasks::Task>>>();

    let mut editing_project: Signal<Option<Project>> = use_signal(|| None);
    let mut editing_icon: Signal<bool> = use_signal(|| false);
    let mut editing_name: Signal<bool> = use_signal(|| false);
    let mut deleting_project: Signal<Option<Project>> = use_signal(|| None);

    let mut projects = rsx!(
        for project in projects_state.iter() {
            div { class: "manage-projects__list__row",
                div { class: "manage-projects__list__row__name",
                    IconButton {
                        icon: project.icon,
                        on_click: {
                            let project = project.clone();
                            move |_| {
                                editing_icon.set(true);
                                editing_project.set(Some(project.clone()));
                            }
                        },
                    }
                    span { {parse::limit_string(&project.name, 38)} }
                }
                div { class: "manage-projects__list__row__funcs",
                    IconButton {
                        icon: if project.starred { IconType::StarCheck } else { IconType::StarCross },
                        on_click: {
                            let project = project.clone();
                            move |_| { toggle_starred(&project, &mut projects_state, &mut toast_dispatch) }
                        },
                        highlighted: project.starred,
                    }
                    IconButton {
                        icon: IconType::Edit,
                        on_click: {
                            let project = project.clone();
                            move |_| {
                                editing_name.set(true);
                                editing_project.set(Some(project.clone()));
                            }
                        },
                    }
                    IconButton {
                        icon: IconType::Delete,
                        on_click: {
                            let project = project.clone();
                            move |_| { deleting_project.set(Some(project.clone())) }
                        },
                    }
                }
            }
        }
    );
    if projects_state.is_empty() {
        projects = rsx!(
            span { class: "projects-none", "You haven't added any projects yet." }
        );
    }
    rsx! (
        CssLinker { asset: asset!("./manage_projects.css") }
        ModalWrapper {
            div { class: styles::add_platform("manage-projects".into()),
                h1 { "Projects" }
                div {
                    id: "projects-list",
                    class: "manage-projects__list",
                    inert: if editing_project.read().is_some() || deleting_project.read().is_some() { true },
                    {projects}
                }
                div {
                    class: "manage-projects__add",
                    inert: if editing_project.read().is_some() || deleting_project.read().is_some() { true },
                    form {
                        onsubmit: move |event| {
                            event.prevent_default();
                            add_project(&new_project_name, &mut projects_state, &mut toast_dispatch);
                        },
                        div { class: "manage-projects__add__input",
                            TextInput {
                                placeholder: "Project name...",
                                value_store: new_project_name,
                            }
                        }
                        div { class: "manage-projects__add__button",
                            AddButton { title: "Add", submit: true }
                        }
                    }
                }
                if editing_project.read().is_some() && *editing_icon.read() {
                    div { class: "manage-projects__edit-wrapper",
                        IconInput {
                            on_close: move |_| {
                                editing_project.set(None);
                                editing_icon.set(false);
                            },
                            on_select: {
                                let project = editing_project.read().clone();
                                move |icon| {
                                    match project.as_ref() {
                                        Some(project) => {
                                            update_icon(project, icon, &mut projects_state, &mut toast_dispatch);
                                            editing_project.set(None);
                                            editing_icon.set(false);
                                        }
                                        None => {
                                            toast_dispatch
                                                .add(
                                                    ToastItem::init(
                                                        "Error".into(),
                                                        "Something went wrong while selecting a new icon.".into(),
                                                        ToastType::Danger,
                                                    ),
                                                );
                                        }
                                    }

                                }
                            },
                        }
                    }
                }
                if editing_project.read().is_some() && *editing_name.read() {
                    div { class: "manage-projects__edit-wrapper",
                        UpdateTextInput {
                            current_name: editing_project().unwrap().name,
                            current_names: projects_state.read().iter().map(|item| item.name.clone()).collect(),
                            current_key: "Project Name",
                            validator: UpdateTextInputValidator::Project,
                            placeholder: "New project name...",
                            on_close: move |_| {
                                editing_project.set(None);
                                editing_name.set(false);
                            },
                            on_update: {
                                let project = editing_project();
                                move |updated_name| {
                                    match project.as_ref() {
                                        Some(project) => {
                                            update_name(
                                                project,
                                                updated_name,
                                                &mut projects_state,
                                                &mut toast_dispatch,
                                            );
                                            editing_project.set(None);
                                            editing_name.set(false);
                                        }
                                        None => {
                                            toast_dispatch
                                                .add(
                                                    ToastItem::init(
                                                        "Error".into(),
                                                        "Something went wrong while updating project name.".into(),
                                                        ToastType::Danger,
                                                    ),
                                                );
                                        }
                                    }
                                }
                            },
                        }
                    }
                }
                if deleting_project.read().is_some() {
                    div { class: "manage-projects__edit-wrapper",
                        ChoiceInput {
                            question: "Would you like to delete all the tasks in this project? Or would you like to move the tasks to your Inbox and just delete the project?",
                            option_1: "Delete Project & Tasks",
                            option_2: "Delete Project Only",
                            on_close: move |_| {
                                deleting_project.set(None);
                            },
                            on_option_1: move |_| {
                                let project = deleting_project.read().clone();
                                match project.as_ref() {
                                    Some(project) => {
                                        if delete_project(
                                            &project,
                                            &mut projects_state,
                                            &mut tasks_state,
                                            &mut view_state,
                                            &mut toast_dispatch,
                                            false,
                                        ) {
                                            deleting_project.set(None);
                                        }
                                    }
                                    None => {
                                        toast_dispatch
                                            .add(
                                                ToastItem::init(
                                                    "Error".into(),
                                                    "Something went wrong while making project deletion type choice."
                                                        .into(),
                                                    ToastType::Danger,
                                                ),
                                            );
                                    }
                                }
                            },
                            on_option_2: move |_| {
                                let project = deleting_project.read().clone();
                                match project.as_ref() {
                                    Some(project) => {
                                        if delete_project(
                                            &project,
                                            &mut projects_state,
                                            &mut tasks_state,
                                            &mut view_state,
                                            &mut toast_dispatch,
                                            true,
                                        ) {
                                            deleting_project.set(None);
                                        }
                                    }
                                    None => {
                                        toast_dispatch
                                            .add(
                                                ToastItem::init(
                                                    "Error".into(),
                                                    "Something went wrong while making project deletion type choice."
                                                        .into(),
                                                    ToastType::Danger,
                                                ),
                                            );
                                    }
                                }
                            },
                        }
                    }
                }
            }
        }

    )
}

fn delete_project(
    project: &Project,
    projects_state: &mut Signal<Vec<Project>>,
    tasks_state: &mut Signal<Vec<tasks::Task>>,
    view_state: &mut Signal<view::ViewState>,
    toast_dispatch: &mut ToastDispatch,
    move_tasks: bool,
) -> bool {
    let mut success = false;
    if move_tasks {
        match projects::delete_and_move_tasks(&project) {
            Ok(()) => {
                for task in tasks_state.write().iter_mut() {
                    if task.project_id == Some(project.id) {
                        task.project_id = None;
                    }
                }
                success = true;
            }
            Err(err) => {
                let _ = log::new("manage_projects.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    format!(
                        "Failed to move tasks to inbox and delete project: {}",
                        project.name
                    ),
                    ToastType::Danger,
                ));
            }
        }
    } else {
        match projects::delete_and_remove_tasks(&project) {
            Ok(()) => {
                tasks_state
                    .write()
                    .retain(|t| t.project_id != Some(project.id));
                success = true;
            }
            Err(err) => {
                let _ = log::new("manage_projects.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    format!("Failed to delete tasks and project: {}", project.name),
                    ToastType::Danger,
                ));
            }
        }
    }
    if success {
        projects_state.write().retain(|p| p.id != project.id);
        let deleted_project_is_selected =
            view_state.read().current_params.project == Some(project.id);
        if deleted_project_is_selected {
            view_state.write().current_params = view::ViewParams {
                task_type: Some(view::TaskType::Inbox),
                project: None,
                tag: None,
            };
        }
        toast_dispatch.add(ToastItem::init(
            "Deleted".into(),
            format!("Deleted project: {}", project.name),
            ToastType::Success,
        ));
    };
    success
}

fn toggle_starred(
    project: &Project,
    projects_state: &mut Signal<Vec<Project>>,
    toast_dispatch: &mut ToastDispatch,
) {
    if project.starred || projects_state.read().iter().filter(|p| p.starred).count() < 5 {
        match projects::toggle_starred(&project) {
            Ok(project_new) => {
                if let Some(p) = projects_state
                    .write()
                    .iter_mut()
                    .find(|p| p.id == project.id)
                {
                    *p = project_new;
                }
            }
            Err(err) => {
                let _ = log::new("manage_projects.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    format!(
                        "Failed to change pinned status of project: {}",
                        project.name,
                    ),
                    ToastType::Danger,
                ));
            }
        }
    } else {
        toast_dispatch.add(ToastItem::init(
            "Error".into(),
            "You already have 5 pinned projects. Un-pin a project to pin a new one.".into(),
            ToastType::Danger,
        ));
    }
}

fn add_project(
    new_project_name: &Signal<String>,
    projects_state: &mut Signal<Vec<Project>>,
    toast_dispatch: &mut ToastDispatch,
) {
    let mut new_project_name = *new_project_name;
    let quantity = projects_state.read().iter().filter(|p| p.starred).count();
    let project_names: Vec<String> = projects_state
        .read()
        .iter()
        .map(|item| item.name.clone())
        .collect();
    let project_name = new_project_name.read().clone();
    let validate = projects::validate(&project_name, &project_names);
    if let Err(err) = validate {
        toast_dispatch.add(ToastItem::init("Error".into(), err, ToastType::Danger));
    } else {
        match projects::add(&project_name, quantity) {
            Ok(project) => {
                projects_state.write().push(project);
                new_project_name.set("".into());
                let _ = document::eval("requestAnimationFrame(() => {requestAnimationFrame(() => {const list = document.getElementById('projects-list');if (list) {list.scrollTop = list.scrollHeight;}});});");
            }
            Err(err) => {
                let _ = log::new("manage_projects.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    "Failed to create new project.".into(),
                    ToastType::Danger,
                ));
            }
        }
    }
}

fn update_icon(
    project: &Project,
    icon: IconType,
    projects_state: &mut Signal<Vec<Project>>,
    toast_dispatch: &mut ToastDispatch,
) {
    match projects::update_icon(&project, &icon) {
        Ok(project_new) => {
            if let Some(p) = projects_state
                .write()
                .iter_mut()
                .find(|p| p.id == project.id)
            {
                *p = project_new;
            }
        }
        Err(err) => {
            let _ = log::new("manage_projects.rs", err.to_string(), LogType::Error);
            toast_dispatch.add(ToastItem::init(
                "Error".into(),
                format!("Failed to change icon of project: {}", project.name,),
                ToastType::Danger,
            ));
        }
    }
}

fn update_name(
    project: &Project,
    updated_name: String,
    projects_state: &mut Signal<Vec<Project>>,
    toast_dispatch: &mut ToastDispatch,
) {
    match projects::update_name(&project, &updated_name) {
        Ok(project_new) => {
            if let Some(p) = projects_state
                .write()
                .iter_mut()
                .find(|p| p.id == project.id)
            {
                *p = project_new;
            }
        }
        Err(err) => {
            let _ = log::new("manage_projects.rs", err.to_string(), LogType::Error);
            toast_dispatch.add(ToastItem::init(
                "Error".into(),
                format!("Failed to change name of project: {}", project.name,),
                ToastType::Danger,
            ));
        }
    }
}
