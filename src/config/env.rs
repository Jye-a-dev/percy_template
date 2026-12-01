/// Compile-time and runtime configuration defaults sourced from `.env`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub app_name: &'static str,
    pub app_url: &'static str,
    pub api_base_url: &'static str,
}

impl AppConfig {
    pub const fn load() -> Self {
        Self {
            app_name: "Percy Template",
            app_url: match option_env!("APP_URL") {
                Some(val) => val,
                None => "http://localhost:5000",
            },
            api_base_url: match option_env!("API_BASE_URL") {
                Some(val) => val,
                None => "http://localhost:8000/api",
            },
        }
    }
}
