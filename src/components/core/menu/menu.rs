use crate::components::buttons::IconButton;
use crate::components::core::menu::nav;
use crate::components::core::CssLinker;
use crate::components::inputs::ThemeInput;
use crate::components::media::icon::IconType;
use crate::components::misc::Separator;
use crate::components::popups::{list_nav::ListNavItem, ListNav};
use crate::core::projects::Project;
use crate::core::tags::Tag;
use crate::core::tasks::Task;
use crate::core::utils::{parse, platform, props, styles, view};
use dioxus::prelude::*;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Default, PartialEq)]
struct TaskCounts {
    all: usize,
    inbox: usize,
    by_project: HashMap<Uuid, usize>,
    by_tag: HashMap<Uuid, usize>,
}

#[derive(Props, Clone, PartialEq)]
pub struct MenuProps {
    is_inert: bool,
}

#[derive(PartialEq)]
enum MenuListAll {
    Projects,
    Tags,
}

#[component]
pub fn Menu(props: MenuProps) -> Element {
    let mut view_state = use_context::<Signal<view::ViewState>>();
    let projects_state = use_context::<Signal<Vec<Project>>>();
    let tags_state = use_context::<Signal<Vec<Tag>>>();
    let tasks_state = use_context::<Signal<Vec<Task>>>();
    let mut menu_list_all: Signal<Option<MenuListAll>> = use_signal(|| None);

    let menu_projects = use_memo(move || {
        projects_state
            .read()
            .iter()
            .filter(|project| project.starred)
            .cloned()
            .collect::<Vec<Project>>()
    });

    let (active_task_type, active_project, active_tag) = {
        let state = view_state.read();
        let params = &state.current_params;
        (params.task_type.clone(), params.project, params.tag)
    };

    let task_counts = use_memo(move || {
        let tasks = tasks_state.read();
        let mut counts = TaskCounts::default();

        for task in tasks.iter().filter(|task| task.completed_at.is_none()) {
            counts.all += 1;
            match task.project_id {
                Some(id) => *counts.by_project.entry(id).or_default() += 1,
                None => counts.inbox += 1,
            }
            for &tag_id in &task.tag_ids {
                *counts.by_tag.entry(tag_id).or_default() += 1;
            }
        }

        counts
    });
    let task_counts = task_counts.read();

    let projects = rsx! (
        for project in menu_projects() {
            nav::NavItem {
                title: format!(
                    "{} ({})",
                    parse::limit_string(&project.name, 20),
                    task_counts.by_project.get(&project.id).copied().unwrap_or(0),
                ),
                icon: project.icon.clone(),
                on_click: {
                    let project_id = project.id.clone();
                    move || {
                        open_task_view(
                            &mut view_state.write(),
                            view::ViewParams {
                                task_type: Some(view::TaskType::Project),
                                project: Some(project_id),
                                tag: None,
                            },
                            &mut menu_list_all,
                        );
                    }
                },
                active: active_task_type == Some(view::TaskType::Project)
                    && active_project == Some(project.id),
            }
        }
        nav::NavItem {
            title: if *menu_list_all.read() == Some(MenuListAll::Projects) { "Close All" } else { "View All" },
            icon: IconType::List,
            on_click: move || {
                open_list_all(&mut menu_list_all, Some(MenuListAll::Projects));
            },
        }
    );

    let menu_tags = use_memo(move || {
        tags_state
            .read()
            .iter()
            .filter(|tag| tag.starred)
            .cloned()
            .collect::<Vec<Tag>>()
    });
    let tags = rsx! (
        for tag in menu_tags() {
            nav::NavItem {
                title: format!(
                    "{} ({})",
                    parse::limit_string(&tag.name, 20),
                    task_counts.by_tag.get(&tag.id).copied().unwrap_or(0),
                ),
                icon: IconType::Tag,
                on_click: {
                    let tag_id = tag.id.clone();
                    move || {
                        open_task_view(
                            &mut view_state.write(),
                            view::ViewParams {
                                task_type: Some(view::TaskType::Tag),
                                project: None,
                                tag: Some(tag_id),
                            },
                            &mut menu_list_all,
                        );
                    }
                },
                active: active_task_type == Some(view::TaskType::Tag) && active_tag == Some(tag.id),
            }
        }
        nav::NavItem {
            title: if *menu_list_all.read() == Some(MenuListAll::Tags) { "Close All" } else { "View All" },
            icon: IconType::List,
            on_click: move || {
                open_list_all(&mut menu_list_all, Some(MenuListAll::Tags));
            },
        }
    );

    let mut menu_class = styles::add_platform("menu".into());
    if view_state.read().mobile_menu_is_open {
        menu_class = format!("{} menu--mobile--open", menu_class);
    }

    rsx!(
        CssLinker { asset: asset!("./menu.css") }
        div { class: menu_class, inert: if props.is_inert { true },
            div { class: "menu__top",
                div { class: "menu__logo",
                    if platform::is_mobile() {
                        IconButton {
                            icon: IconType::Back,
                            background: props::ColourProp::Primary,
                            icon_size: props::SizeProp::Large,
                            on_click: move |_| {
                                view_state.write().mobile_menu_is_open = false;
                                menu_list_all.set(None);
                            },
                        }
                    }
                    "JanToDo"
                }
                nav::NavItem {
                    title: format!("Inbox ({})", task_counts.inbox),
                    icon: IconType::Inbox,
                    on_click: move || {
                        open_task_view(
                            &mut view_state.write(),
                            view::ViewParams {
                                task_type: Some(view::TaskType::Inbox),
                                project: None,
                                tag: None,
                            },
                            &mut menu_list_all,
                        );
                    },
                    active: view_state
                        .read()
                        .cloned()
                        .current_params
                        .task_type
                        .is_some_and(|task_type| task_type == view::TaskType::Inbox),
                }
                nav::NavItem {
                    title: format!("All Tasks ({})", task_counts.all),
                    icon: IconType::List,
                    on_click: move || {
                        open_task_view(
                            &mut view_state.write(),
                            view::ViewParams {
                                task_type: Some(view::TaskType::All),
                                project: None,
                                tag: None,
                            },
                            &mut menu_list_all,
                        );
                    },
                    active: view_state
                        .read()
                        .cloned()
                        .current_params
                        .task_type
                        .is_some_and(|task_type| task_type == view::TaskType::All),
                }
                Separator {
                    align: props::AlignProp::Left,
                    colour: props::ColourProp::Light,
                }
                nav::NavList {
                    title: "Projects",
                    manage_on_click: Some(
                        Callback::new(move |_| {
                            open_modal(
                                &mut view_state.write(),
                                view::ModalType::ManageProjects,
                                &mut menu_list_all,
                            );
                        }),
                    ),
                    {projects}
                }
                Separator {
                    align: props::AlignProp::Left,
                    colour: props::ColourProp::Light,
                }
                nav::NavList {
                    title: "Tags",
                    manage_on_click: Some(
                        Callback::new(move |_| {
                            open_modal(
                                &mut view_state.write(),
                                view::ModalType::ManageTags,
                                &mut menu_list_all,
                            )
                        }),
                    ),
                    {tags}
                }
            }
            nav::NavItem {
                title: "Settings",
                icon: IconType::Settings,
                on_click: move || {
                    open_settings_view(
                        &mut view_state.write(),
                        view::ViewParams {
                            task_type: None,
                            project: None,
                            tag: None,
                        },
                        &mut menu_list_all,
                    );
                },
            }
            ThemeInput {}
            if *menu_list_all.read() == Some(MenuListAll::Projects) {
                ListNav {
                    title: "All Projects",
                    on_close: move |_| {
                        menu_list_all.set(None);
                    },
                    items: projects_state
                        .read()
                        .iter()
                        .map(|project| ListNavItem {
                            id: project.id.to_string(),
                            title: format!(
                                "{} ({})",
                                parse::limit_string(&project.name, 20),
                                task_counts.by_project.get(&project.id).copied().unwrap_or(0),
                            ),
                            icon: project.icon,
                            on_click: Callback::new({
                                let project_id = project.id.clone();
                                move |_| {
                                    open_task_view(
                                        &mut view_state.write(),
                                        view::ViewParams {
                                            task_type: Some(view::TaskType::Project),
                                            project: Some(project_id),
                                            tag: None,
                                        },
                                        &mut menu_list_all,
                                    );
                                }
                            }),
                        })
                        .collect(),
                }
            }
            if *menu_list_all.read() == Some(MenuListAll::Tags) {
                ListNav {
                    title: "All Tags",
                    on_close: move |_| {
                        menu_list_all.set(None);
                    },
                    items: tags_state
                        .read()
                        .iter()
                        .map(|tag| ListNavItem {
                            id: tag.id.to_string(),
                            title: format!(
                                "{} ({})",
                                parse::limit_string(&tag.name, 20),
                                task_counts.by_tag.get(&tag.id).copied().unwrap_or(0),
                            ),
                            icon: IconType::Tag,
                            on_click: Callback::new({
                                let tag_id = tag.id.clone();
                                move |_| {
                                    open_task_view(
                                        &mut view_state.write(),
                                        view::ViewParams {
                                            task_type: Some(view::TaskType::Tag),
                                            project: None,
                                            tag: Some(tag_id),
                                        },
                                        &mut menu_list_all,
                                    );
                                }
                            }),
                        })
                        .collect(),
                }
            }
        }
    )
}

fn open_task_view(
    state: &mut view::ViewState,
    params: view::ViewParams,
    list_all: &mut Signal<Option<MenuListAll>>,
) {
    state.current_modal = None;
    state.mobile_menu_is_open = false;
    list_all.set(None);
    state.current_view = Some(view::ViewType::Tasks);
    state.current_params = params;
}

fn open_settings_view(
    state: &mut view::ViewState,
    params: view::ViewParams,
    list_all: &mut Signal<Option<MenuListAll>>,
) {
    state.current_modal = None;
    state.mobile_menu_is_open = false;
    list_all.set(None);
    state.current_view = Some(view::ViewType::Settings);
    state.current_params = params;
}

fn open_list_all(state: &mut Signal<Option<MenuListAll>>, value: Option<MenuListAll>) {
    let same_list = *state.read() == value;
    let next = if same_list { None } else { value };
    state.set(next);
}

fn open_modal(
    state: &mut view::ViewState,
    modal: view::ModalType,
    list_all: &mut Signal<Option<MenuListAll>>,
) {
    state.mobile_menu_is_open = false;
    list_all.set(None);
    state.current_modal = Some(modal);
}
