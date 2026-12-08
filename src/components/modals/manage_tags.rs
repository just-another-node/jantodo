use crate::core::settings::colours::RGB;
use crate::core::tags::{self, Tag};
use crate::core::tasks;
use crate::core::utils::log::{self, LogType};
use crate::core::utils::{parse, props::SizeProp, styles, view};
use dioxus::prelude::*;

use crate::components::buttons::{AddButton, ColourButton, IconButton};
use crate::components::core::CssLinker;
use crate::components::feedback::toast::ToastType;
use crate::components::feedback::toast_stack::{ToastDispatch, ToastItem};
use crate::components::inputs::update_text_input::{UpdateTextInput, UpdateTextInputValidator};
use crate::components::inputs::{ChoiceInput, ColourInput, TextInput};
use crate::components::media::icon::IconType;
use crate::components::modals::ModalWrapper;

#[component]
pub fn ManageTags() -> Element {
    let new_tag_name: Signal<String> = use_signal(|| String::new());
    let mut toast_dispatch = use_context::<ToastDispatch>();
    let mut tags_state: Signal<Vec<Tag>> = use_context();
    let mut tasks_state: Signal<Vec<tasks::Task>> = use_context();
    let mut view_state: Signal<view::ViewState> = use_context();

    let mut editing_tag: Signal<Option<Tag>> = use_signal(|| None);
    let mut editing_colour: Signal<bool> = use_signal(|| false);
    let mut editing_name: Signal<bool> = use_signal(|| false);
    let mut deleting_tag: Signal<Option<Tag>> = use_signal(|| None);

    let mut tags = rsx!(
        for tag in tags_state.iter() {
            div { class: "manage-tags__list__row",
                div { class: "manage-tags__list__row__name",
                    ColourButton {
                        colour: tag.colour,
                        on_click: {
                            let tag = tag.clone();
                            move |_| {
                                editing_colour.set(true);
                                editing_tag.set(Some(tag.clone()));
                            }
                        },
                        size: SizeProp::Small,
                    }
                    span { {parse::limit_string(&tag.name, 38)} }
                }
                div { class: "manage-tags__list__row__funcs",
                    IconButton {
                        icon: if tag.starred { IconType::StarCheck } else { IconType::StarCross },
                        on_click: {
                            let tag = tag.clone();
                            move |_| { toggle_starred(&tag, &mut tags_state, &mut toast_dispatch) }
                        },
                        highlighted: tag.starred,
                    }
                    IconButton {
                        icon: IconType::Edit,
                        on_click: {
                            let tag = tag.clone();
                            move |_| {
                                editing_name.set(true);
                                editing_tag.set(Some(tag.clone()));
                            }
                        },
                    }
                    IconButton {
                        icon: IconType::Delete,
                        on_click: {
                            let tag = tag.clone();
                            move |_| { deleting_tag.set(Some(tag.clone())) }
                        },
                    }
                }
            }
        }
    );
    if tags_state().is_empty() {
        tags = rsx!(
            span { class: "tags-none", "You haven't added any tags yet." }
        );
    }
    rsx! (
        CssLinker { asset: asset!("./manage_tags.css") }
        ModalWrapper {
            div { class: styles::add_platform("manage-tags".into()),
                h1 { "Tags" }
                div {
                    id: "tags-list",
                    class: "manage-tags__list",
                    inert: if editing_tag.read().is_some() || deleting_tag.read().is_some() { true },
                    {tags}
                }
                div {
                    class: "manage-tags__add",
                    inert: if editing_tag.read().is_some() || deleting_tag.read().is_some() { true },
                    form {
                        onsubmit: move |event| {
                            event.prevent_default();
                            add_tag(&new_tag_name, &mut tags_state, &mut toast_dispatch);
                        },
                        div { class: "manage-tags__add__input",
                            TextInput {
                                placeholder: "Tag name...",
                                value_store: new_tag_name,
                            }
                        }
                        div { class: "manage-tags__add__button",
                            AddButton { title: "Add", submit: true }
                        }
                    }
                }
                if editing_tag.read().is_some() && *editing_colour.read() {
                    div { class: "manage-tags__edit-wrapper",
                        ColourInput {
                            initial_colour: editing_tag.read().clone().unwrap(),
                            presets: vec![
                                RGB(252, 145, 39),
                                RGB(244, 227, 44),
                                RGB(113, 219, 75),
                                RGB(75, 214, 219),
                                RGB(40, 145, 226),
                                RGB(44, 54, 242),
                                RGB(152, 74, 240),
                                RGB(248, 143, 255),
                                RGB(255, 43, 191),
                            ],
                            on_close: move |_| {
                                editing_tag.set(None);
                                editing_colour.set(false);
                            },
                            on_select: {
                                let tag = editing_tag.read().clone();
                                move |colour| {
                                    match tag.as_ref() {
                                        Some(tag) => {
                                            update_colour(tag, colour, &mut tags_state, &mut toast_dispatch);
                                            editing_tag.set(None);
                                            editing_colour.set(false);
                                        }
                                        None => {
                                            toast_dispatch
                                                .add(
                                                    ToastItem::init(
                                                        "Error".into(),
                                                        "Something went wrong while updating tag colour.".into(),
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
                if editing_tag.read().is_some() && *editing_name.read() {
                    div { class: "manage-tags__edit-wrapper",
                        UpdateTextInput {
                            current_name: editing_tag().unwrap().name,
                            current_names: tags_state.read().iter().map(|item| item.name.clone()).collect(),
                            current_key: "Tag Name",
                            validator: UpdateTextInputValidator::Tag,
                            placeholder: "New tag name...",
                            on_close: move |_| {
                                editing_tag.set(None);
                                editing_name.set(false);
                            },
                            on_update: {
                                let tag = editing_tag();
                                move |updated_name| {
                                    match tag.as_ref() {
                                        Some(tag) => {
                                            update_name(tag, updated_name, &mut tags_state, &mut toast_dispatch);
                                            editing_tag.set(None);
                                            editing_name.set(false);
                                        }
                                        None => {
                                            toast_dispatch
                                                .add(
                                                    ToastItem::init(
                                                        "Error".into(),
                                                        "Something went wrong while updating tag name.".into(),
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
                if deleting_tag.read().is_some() {
                    div { class: "manage-tags__edit-wrapper",
                        ChoiceInput {
                            question: "Would you like to delete this tag from all task? Or would you like to delete all tasks with this tag?",
                            option_1: "Delete Tag from Tasks",
                            option_2: "Delete Tasks with Tag",
                            on_close: move |_| {
                                deleting_tag.set(None);
                            },
                            on_option_1: move |_| {
                                let tag = deleting_tag.read().clone();
                                match tag.as_ref() {
                                    Some(tag) => {
                                        if delete_tag(
                                            &tag,
                                            &mut tags_state,
                                            &mut tasks_state,
                                            &mut view_state,
                                            &mut toast_dispatch,
                                            false,
                                        ) {
                                            deleting_tag.set(None);
                                        }
                                    }
                                    None => {
                                        toast_dispatch
                                            .add(
                                                ToastItem::init(
                                                    "Error".into(),
                                                    "Something went wrong while making tag deletion type choice."
                                                        .into(),
                                                    ToastType::Danger,
                                                ),
                                            );
                                    }
                                }
                            },
                            on_option_2: move |_| {
                                let tag = deleting_tag.read().clone();
                                match tag.as_ref() {
                                    Some(tag) => {
                                        if delete_tag(
                                            &tag,
                                            &mut tags_state,
                                            &mut tasks_state,
                                            &mut view_state,
                                            &mut toast_dispatch,
                                            true,
                                        ) {
                                            deleting_tag.set(None);
                                        }
                                    }
                                    None => {
                                        toast_dispatch
                                            .add(
                                                ToastItem::init(
                                                    "Error".into(),
                                                    "Something went wrong while making tag deletion type choice."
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

fn delete_tag(
    tag: &Tag,
    tags_state: &mut Signal<Vec<Tag>>,
    tasks_state: &mut Signal<Vec<tasks::Task>>,
    view_state: &mut Signal<view::ViewState>,
    toast_dispatch: &mut ToastDispatch,
    delete_tasks: bool,
) -> bool {
    let mut success = false;
    if delete_tasks {
        match tags::delete_and_remove_tasks(&tag) {
            Ok(()) => {
                tasks_state.write().retain(|t| !t.tag_ids.contains(&tag.id));
                success = true;
            }
            Err(err) => {
                let _ = log::new("manage_tags.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    format!(
                        "Failed to delete all tasks associated with tag and delete tag: {}",
                        tag.name
                    ),
                    ToastType::Danger,
                ));
            }
        }
    } else {
        match tags::delete_and_remove_tags(&tag) {
            Ok(()) => {
                for task in tasks_state.write().iter_mut() {
                    task.tag_ids.retain(|tid| tid.to_owned() != tag.id);
                }
                success = true;
            }
            Err(err) => {
                let _ = log::new("manage_tags.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    format!(
                        "Failed to remove tag from all tasks and delete tag: {}",
                        tag.name
                    ),
                    ToastType::Danger,
                ));
            }
        }
    }

    if success {
        tags_state.write().retain(|t| t.id != tag.id);
        let deleted_tag_is_selected = view_state.read().current_params.tag == Some(tag.id);
        if deleted_tag_is_selected {
            view_state.write().current_params = view::ViewParams {
                task_type: Some(view::TaskType::Inbox),
                project: None,
                tag: None,
            };
        }
        toast_dispatch.add(ToastItem::init(
            "Deleted".into(),
            format!("Deleted tag: {}", tag.name),
            ToastType::Success,
        ));
    };
    success
}

fn toggle_starred(
    tag: &Tag,
    tags_state: &mut Signal<Vec<Tag>>,
    toast_dispatch: &mut ToastDispatch,
) {
    if tag.starred || tags_state.read().iter().filter(|p| p.starred).count() < 5 {
        match tags::toggle_starred(&tag) {
            Ok(tag_new) => {
                if let Some(t) = tags_state.write().iter_mut().find(|t| t.id == tag.id) {
                    *t = tag_new;
                }
            }
            Err(err) => {
                let _ = log::new("manage_tags.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    format!("Failed to change pinned status of tag: {}", tag.name,),
                    ToastType::Danger,
                ));
            }
        }
    } else {
        toast_dispatch.add(ToastItem::init(
            "Error".into(),
            "You already have 5 pinned tags. Un-pin a tag to pin a new one.".into(),
            ToastType::Danger,
        ));
    }
}

fn add_tag(
    new_tag_name: &Signal<String>,
    tags_state: &mut Signal<Vec<Tag>>,
    toast_dispatch: &mut ToastDispatch,
) {
    let mut new_tag_name = *new_tag_name;
    let quantity = tags_state.read().iter().filter(|t| t.starred).count();
    let tag_names: Vec<String> = tags_state
        .read()
        .iter()
        .map(|item| item.name.clone())
        .collect();
    let tag_name = new_tag_name.read().clone();
    let validate = tags::validate(&tag_name, &tag_names);
    if let Err(err) = validate {
        toast_dispatch.add(ToastItem::init("Error".into(), err, ToastType::Danger));
    } else {
        match tags::add(&tag_name, quantity) {
            Ok(tag) => {
                tags_state.write().push(tag);
                new_tag_name.set("".into());
                let _ = document::eval("requestAnimationFrame(() => {requestAnimationFrame(() => {const list = document.getElementById('tags-list');if (list) {list.scrollTop = list.scrollHeight;}});});");
            }
            Err(err) => {
                let _ = log::new("manage_tags.rs", err.to_string(), LogType::Error);
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    "Failed to create new tag.".into(),
                    ToastType::Danger,
                ));
            }
        }
    }
}

fn update_colour(
    tag: &Tag,
    colour: RGB,
    tags_state: &mut Signal<Vec<Tag>>,
    toast_dispatch: &mut ToastDispatch,
) {
    match tags::update_colour(&tag, &colour) {
        Ok(tag_new) => {
            if let Some(t) = tags_state.write().iter_mut().find(|t| t.id == tag.id) {
                *t = tag_new;
            }
        }
        Err(err) => {
            let _ = log::new("manage_tags.rs", err.to_string(), LogType::Error);
            toast_dispatch.add(ToastItem::init(
                "Error".into(),
                format!("Failed to change colour of tag: {}", tag.name,),
                ToastType::Danger,
            ));
        }
    }
}

fn update_name(
    tag: &Tag,
    updated_name: String,
    tags_state: &mut Signal<Vec<Tag>>,
    toast_dispatch: &mut ToastDispatch,
) {
    match tags::update_name(&tag, &updated_name) {
        Ok(tag_new) => {
            if let Some(t) = tags_state.write().iter_mut().find(|t| t.id == tag.id) {
                *t = tag_new;
            }
        }
        Err(err) => {
            let _ = log::new("manage_tags.rs", err.to_string(), LogType::Error);
            toast_dispatch.add(ToastItem::init(
                "Error".into(),
                format!("Failed to change name of tag: {}", tag.name,),
                ToastType::Danger,
            ));
        }
    }
}
