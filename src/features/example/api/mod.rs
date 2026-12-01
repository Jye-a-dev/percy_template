use crate::config::env::AppConfig;
use crate::features::example::types::TaskItem;

/// Seed data for the interactive Percy Virtual DOM example feature.
pub fn fetch_initial_tasks() -> Vec<TaskItem> {
    vec![
        TaskItem {
            id: 1,
            title: "Khởi chạy Percy Virtual DOM với diff & patch".to_string(),
            category: "Core".to_string(),
            completed: true,
        },
        TaskItem {
            id: 2,
            title: "Xác thực biểu mẫu bằng crate validator".to_string(),
            category: "Validation".to_string(),
            completed: false,
        },
        TaskItem {
            id: 3,
            title: "Biên dịch Tailwind CSS v4 qua @tailwindcss/cli".to_string(),
            category: "Styling".to_string(),
            completed: false,
        },
    ]
}

/// Build the target API endpoint URL from `AppConfig`.
pub fn tasks_endpoint(config: &AppConfig) -> String {
    format!("{}/tasks", config.api_base_url.trim_end_matches('/'))
}

/// Serialize current tasks to pretty JSON for inspection/debugging.
pub fn serialize_tasks_payload(tasks: &[TaskItem]) -> String {
    serde_json::to_string_pretty(tasks).unwrap_or_else(|_| "[]".to_string())
}
