use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTaskInput {
    #[validate(length(
        min = 3,
        max = 80,
        message = "Tiêu đề công việc phải từ 3 đến 80 ký tự."
    ))]
    pub title: String,

    #[validate(length(min = 2, max = 24, message = "Nhóm phân loại phải từ 2 đến 24 ký tự."))]
    pub category: String,
}

impl CreateTaskInput {
    pub fn validate_input(&self) -> Result<(), String> {
        self.validate().map_err(|errors| {
            errors
                .field_errors()
                .values()
                .flat_map(|errs| errs.iter())
                .filter_map(|err| err.message.as_ref().map(|m| m.to_string()))
                .collect::<Vec<_>>()
                .join(" ")
        })
    }
}
