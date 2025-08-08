use std::env;

#[derive(Debug, Clone)]
pub enum RunEnvironment {
    Development,
    Production,
}

impl RunEnvironment {
    pub fn from_env() -> Self {
        match env::var("RUN_ENV").unwrap_or_else(|_| "development".into()).to_lowercase().as_str() {
            "production" => RunEnvironment::Production,
            _ => RunEnvironment::Development,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            RunEnvironment::Development => "development",
            RunEnvironment::Production => "production",
        }
    }
}