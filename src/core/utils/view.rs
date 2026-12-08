use uuid::Uuid;

#[derive(Clone)]
pub enum ModalType {
    ManageProjects,
    ManageTags,
    AddTask,
}

#[derive(Clone)]
pub enum ViewType {
    Settings,
    Tasks,
}

#[derive(Clone, PartialEq)]
pub enum TaskType {
    Inbox,
    All,
    Project,
    Tag,
}

#[derive(Clone)]
pub struct ViewParams {
    pub task_type: Option<TaskType>,
    pub project: Option<Uuid>,
    pub tag: Option<Uuid>,
}
impl ViewParams {
    pub fn init() -> Self {
        ViewParams {
            task_type: Some(TaskType::Inbox),
            project: None,
            tag: None,
        }
    }
}

#[derive(Clone)]
pub struct ViewState {
    pub current_modal: Option<ModalType>,
    pub current_view: Option<ViewType>,
    pub current_params: ViewParams,
    pub mobile_menu_is_open: bool,
}

impl ViewState {
    pub fn init() -> Self {
        ViewState {
            current_modal: None,
            current_view: Some(ViewType::Tasks),
            current_params: ViewParams::init(),
            mobile_menu_is_open: false,
        }
    }
}
