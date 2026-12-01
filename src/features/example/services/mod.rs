use std::cell::RefCell;
use std::rc::Rc;

use percy_dom::PercyDom;

use crate::features::example::api::fetch_initial_tasks;
use crate::features::example::schemas::CreateTaskInput;
use crate::features::example::types::{ExampleState, TaskFilter, TaskItem, TaskStats};

#[derive(Clone)]
pub struct ExampleStore {
    state: Rc<RefCell<ExampleState>>,
    pdom: Rc<RefCell<Option<PercyDom>>>,
}

impl Default for ExampleStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ExampleStore {
    pub fn new() -> Self {
        let initial_tasks = fetch_initial_tasks();
        let next_id = initial_tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;

        let state = ExampleState {
            tasks: initial_tasks,
            next_id,
            draft_title: String::new(),
            draft_category: "Feature".to_string(),
            filter: TaskFilter::All,
            validation_error: None,
            status_message: None,
        };

        Self {
            state: Rc::new(RefCell::new(state)),
            pdom: Rc::new(RefCell::new(None)),
        }
    }

    pub fn attach_pdom(&self, pdom: PercyDom) {
        *self.pdom.borrow_mut() = Some(pdom);
    }

    pub fn snapshot(&self) -> ExampleState {
        self.state.borrow().clone()
    }

    pub fn visible_tasks(&self) -> Vec<TaskItem> {
        let state = self.state.borrow();
        state
            .tasks
            .iter()
            .filter(|task| match state.filter {
                TaskFilter::All => true,
                TaskFilter::Active => !task.completed,
                TaskFilter::Completed => task.completed,
            })
            .cloned()
            .collect()
    }

    pub fn stats(&self) -> TaskStats {
        let state = self.state.borrow();
        let total = state.tasks.len();
        let completed = state.tasks.iter().filter(|t| t.completed).count();
        TaskStats {
            total,
            active: total.saturating_sub(completed),
            completed,
        }
    }

    pub fn set_draft_title(&self, title: String) {
        let mut state = self.state.borrow_mut();
        state.draft_title = title;
        if state.validation_error.is_some() {
            state.validation_error = None;
        }
    }

    pub fn set_draft_category(&self, category: String) {
        let mut state = self.state.borrow_mut();
        state.draft_category = category;
        if state.validation_error.is_some() {
            state.validation_error = None;
        }
    }

    pub fn submit_task(&self) {
        let (title, category) = {
            let state = self.state.borrow();
            (
                state.draft_title.trim().to_string(),
                state.draft_category.trim().to_string(),
            )
        };

        let input = CreateTaskInput { title, category };
        match input.validate_input() {
            Ok(()) => {
                let mut state = self.state.borrow_mut();
                let id = state.next_id;
                state.next_id += 1;
                state.tasks.insert(
                    0,
                    TaskItem {
                        id,
                        title: input.title,
                        category: input.category,
                        completed: false,
                    },
                );
                state.draft_title.clear();
                state.validation_error = None;
                state.status_message = Some(format!("Đã thêm tác vụ #{id} qua Percy VDOM patch."));
            }
            Err(message) => {
                let mut state = self.state.borrow_mut();
                state.validation_error = Some(message);
                state.status_message = None;
            }
        }
    }

    pub fn toggle_task(&self, id: u32) {
        let mut state = self.state.borrow_mut();
        if let Some(task) = state.tasks.iter_mut().find(|t| t.id == id) {
            task.completed = !task.completed;
            state.status_message = Some(format!(
                "Cập nhật trạng thái tác vụ #{id}: {}.",
                if task.completed {
                    "Hoàn thành"
                } else {
                    "Đang làm"
                }
            ));
        }
    }

    pub fn remove_task(&self, id: u32) {
        let mut state = self.state.borrow_mut();
        state.tasks.retain(|t| t.id != id);
        state.status_message = Some(format!("Đã xóa tác vụ #{id}."));
    }

    pub fn set_filter(&self, filter: TaskFilter) {
        let mut state = self.state.borrow_mut();
        state.filter = filter;
    }

    pub fn clear_completed(&self) {
        let mut state = self.state.borrow_mut();
        let before = state.tasks.len();
        state.tasks.retain(|t| !t.completed);
        let removed = before.saturating_sub(state.tasks.len());
        state.status_message = Some(format!("Đã dọn {removed} tác vụ đã hoàn thành."));
    }

    pub fn rerender(&self, render_fn: impl Fn(&ExampleStore) -> percy_dom::VirtualNodeWebSys) {
        let next_vdom = render_fn(self);
        if let Some(pdom) = self.pdom.borrow_mut().as_mut() {
            pdom.update(next_vdom);
        }
    }
}
