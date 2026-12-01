use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: u32,
    pub title: String,
    pub category: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskFilter {
    All,
    Active,
    Completed,
}

impl TaskFilter {
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::Active => "Đang làm",
            Self::Completed => "Hoàn thành",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExampleState {
    pub tasks: Vec<TaskItem>,
    pub next_id: u32,
    pub draft_title: String,
    pub draft_category: String,
    pub filter: TaskFilter,
    pub validation_error: Option<String>,
    pub status_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskStats {
    pub total: usize,
    pub active: usize,
    pub completed: usize,
}
